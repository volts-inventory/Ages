//! M8-CHECKPOINT-SERDE (D-124): the SIDECAR checkpoint store.
//!
//! A checkpoint is the complete loop-carried kernel state — a [`ResumePoint`]`{tick, world, epoch}`
//! (L128) — which lets `reproduce`/scrub-to-tick RESUME from the nearest committed state instead of
//! re-running from genesis (D-124). Full-state checkpoints are multi-MB at production `n_cells`, so
//! the store is a SEPARATE sidecar FILE (`<record>.ckpt`), NEVER inlined into the sparse NDJSON feed
//! (D-2/D-124/D-130). The sidecar is keyed by the header keyframe cadence: a record `<rec>` gets one
//! sidecar `<rec>.ckpt` carrying the latest committed checkpoint (the cadence/multi-keyframe index is
//! the M8-REPLAY-SCRUB consumer's concern — this module lands the store + the acceleration seam only).
//!
//! # Determinism contract (the WHOLE point — D-124 / NF-1 / L128)
//!
//! A `ResumePoint` written here → read back → fed to
//! [`crate::reproduce::reproduce_to_tick_to_writer`] as `Some(resume)` recomputes the segment
//! `[checkpoint.tick, target)` BYTE-IDENTICALLY to a genesis reproduce to the same tick. The sidecar
//! is pure ACCELERATION: it never changes the result, only skips re-running the prefix.
//!
//! # Provenance guard (D-124 — the sidecar may only ACCELERATE, never change the result)
//!
//! "Acceleration only" must hold EVEN when a stale, foreign, or corrupt `.ckpt` sits next to a record.
//! A resumed run trusts the checkpoint's `(world, epoch, tick)` as the loop-carried state, so resuming
//! from a checkpoint built for a DIFFERENT record (a different seed/header, or a different `n_cells`
//! grid dim) would emit ticks `[checkpoint.tick, target)` that DIVERGE from the genesis trajectory —
//! silently breaking NF-1. To prevent that, every sidecar carries the PROVENANCE of the record it was
//! built from — the record header's [`Header::reproduce_key`] AND its `n_cells` grid dim (the
//! `reproduce_key` deliberately does NOT cover `n_cells`, so both are needed to pin identity). Before
//! resuming, [`reproduce_to_tick_via_checkpoint`] reconstructs the record's header and compares: on ANY
//! mismatch (or any read/parse failure) it DROPS the checkpoint and falls back to a genesis reproduce.
//! The sidecar can therefore only ever accelerate — never change the byte-identical result.
//!
//! # Format
//!
//! `serde_json` over a flat [`CheckpointDto`] — no new heavyweight dep, and a multi-MB JSON
//! checkpoint is acceptable (D-124). The `epoch` is stored as its canonical
//! [`EpochClass::index`](ages_schedule::EpochClass::index) `u8` (0..[`N_EPOCHS`](ages_constants::N_EPOCHS))
//! so the sidecar needs NO serde derive on the foreign `ages_schedule::EpochClass`; the index is the
//! FROZEN canonical order ([`EpochClass::INDEX_ORDER`](ages_schedule::EpochClass::INDEX_ORDER)).
//!
//! # Totality (NF-7)
//!
//! Every fallible path returns a [`CheckpointError`] VALUE — no `unwrap`/`expect`/`panic`. A malformed
//! sidecar (bad JSON, a length-violating `FixedCap`, an out-of-range epoch index) is a returned error.

use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use ages_constants::ConstantsProfile;
use ages_schedule::EpochClass;
use ages_world::{Header, WorldState};
use serde::{Deserialize, Serialize};

use ages_edge::FeedWriter;

use crate::reproduce::{reproduce_to_tick_to_writer, ReproduceError};
use crate::run::{header_for, ResumePoint, DEFAULT_STEPS};

/// The sidecar filename suffix appended to a record path to key its checkpoint store (`<rec>.ckpt`).
pub const CHECKPOINT_SIDECAR_SUFFIX: &str = ".ckpt";

/// A checkpoint-store failure — every variant is a returned VALUE (NF-7; never a panic).
#[derive(Debug)]
pub enum CheckpointError {
    /// Failed to write the sidecar file.
    Write {
        /// The sidecar path that could not be written.
        path: String,
        /// The underlying I/O error.
        source: io::Error,
    },
    /// Failed to read the sidecar file.
    Read {
        /// The sidecar path that could not be read.
        path: String,
        /// The underlying I/O error.
        source: io::Error,
    },
    /// The sidecar JSON could not be (de)serialized.
    Serde {
        /// The sidecar path involved.
        path: String,
        /// A human-readable description of the serde failure.
        detail: String,
    },
    /// The stored epoch index was outside the canonical `0..N_EPOCHS` range (a corrupt sidecar).
    EpochIndexOutOfRange {
        /// The out-of-range stored index.
        index: u8,
    },
    /// Reproducing from the recovered checkpoint failed (an I/O / header / `reproduce_key` failure).
    Reproduce(ReproduceError),
}

impl fmt::Display for CheckpointError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Write { path, source } => {
                write!(f, "failed to write checkpoint sidecar {path}: {source}")
            }
            Self::Read { path, source } => {
                write!(f, "failed to read checkpoint sidecar {path}: {source}")
            }
            Self::Serde { path, detail } => {
                write!(f, "malformed checkpoint sidecar {path}: {detail}")
            }
            Self::EpochIndexOutOfRange { index } => {
                write!(f, "checkpoint epoch index {index} out of range 0..N_EPOCHS")
            }
            Self::Reproduce(e) => write!(f, "reproduce from checkpoint failed: {e}"),
        }
    }
}

impl std::error::Error for CheckpointError {}

impl From<ReproduceError> for CheckpointError {
    fn from(e: ReproduceError) -> Self {
        Self::Reproduce(e)
    }
}

/// The on-disk sidecar payload — a flat, serde-derivable mirror of a [`ResumePoint`] PLUS the
/// PROVENANCE of the record it was built from (the D-124 acceleration-only guard).
///
/// `epoch_index` is the canonical [`EpochClass::index`] `u8`; the `world` carries the full committed
/// [`WorldState`] (the multi-MB payload, serializable behind `ages-world/checkpoint`). The provenance
/// triple `(reproduce_key, seed, n_cells)` pins the sidecar to EXACTLY one record so a stale/foreign
/// `.ckpt` is rejected before it can change a reproduce's bytes (see the module-level provenance guard).
#[derive(Serialize, Deserialize)]
struct CheckpointDto {
    /// The macro-tick at which the committed state holds (the next step executes AT this tick).
    tick: u64,
    /// The committed epoch going INTO `tick`, stored as its canonical `0..N_EPOCHS` index.
    epoch_index: u8,
    /// PROVENANCE: the source record header's [`Header::reproduce_key`] —
    /// `(draw_schema_version, constants_content_fp, build_platform_fp)`. A sidecar from a different
    /// build/constants/draw-schema mismatches here and is rejected (degrade to genesis).
    reproduce_key: (u16, u64, u64),
    /// PROVENANCE: the source record's `seed`. The `reproduce_key` does NOT cover the seed (two seeds
    /// on the same build share a `reproduce_key`), so it is stored explicitly to pin record identity.
    seed: u64,
    /// PROVENANCE: the source record's `n_cells` grid dim. The `reproduce_key` does NOT cover `n_cells`
    /// (reproduce.rs guards it separately), so a checkpoint of a different grid size must be rejected.
    n_cells: u32,
    /// The full committed world at `tick`.
    world: WorldState,
}

/// The record-identity provenance carried by a sidecar — the `(reproduce_key, seed, n_cells)` triple
/// that pins a checkpoint to EXACTLY one record (the D-124 acceleration-only guard). Two distinct runs
/// cannot collide on all three, so an equal triple proves the sidecar belongs to this record.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CheckpointProvenance {
    /// The source record header's [`Header::reproduce_key`] (draw-schema / constants / build axes).
    pub reproduce_key: (u16, u64, u64),
    /// The source record's `seed` (not covered by `reproduce_key`).
    pub seed: u64,
    /// The source record's `n_cells` grid dim (not covered by `reproduce_key`).
    pub n_cells: u32,
}

impl CheckpointProvenance {
    /// Extract the provenance triple a sidecar must match from a record's [`Header`].
    #[must_use]
    fn from_header(header: &Header) -> Self {
        Self {
            reproduce_key: header.reproduce_key(),
            seed: header.seed,
            n_cells: header.grid.n_cells,
        }
    }
}

/// A sidecar checkpoint read back from disk: the typed [`ResumePoint`] PLUS the record
/// [`CheckpointProvenance`] the caller compares against the target record before resuming (the D-124
/// acceleration-only guard).
#[derive(Clone, Debug)]
pub struct Checkpoint {
    /// The committed loop-carried state to resume from.
    pub resume: ResumePoint,
    /// The provenance of the record this sidecar was built from — compared against the target record's
    /// identity before any resume (a mismatch degrades to a genesis reproduce).
    pub provenance: CheckpointProvenance,
}

/// Map an [`EpochClass`] to its canonical stable `u8` index for the sidecar (total, FROZEN order).
///
/// Symmetric with [`index_to_epoch`]: `index()` returns a value in `0..N_EPOCHS` (== 5) by
/// construction, so it ALWAYS fits in a `u8` and the cast is exact. The `debug_assert!` documents +
/// enforces that invariant in debug/test builds (so a future epoch-set growth past `u8::MAX` is caught
/// loudly) rather than silently mapping an over-range index to epoch 0 — which would have been an
/// asymmetric, lossy inverse of the erroring `index_to_epoch`. `N_EPOCHS == 5 <= u8::MAX`, so the cast
/// is lossless and total (NF-7): no `unwrap`/`panic` on any real value.
fn epoch_to_index(epoch: EpochClass) -> u8 {
    let idx = epoch.index();
    debug_assert!(
        idx < ages_constants::N_EPOCHS,
        "EpochClass::index() {idx} out of the canonical 0..N_EPOCHS range — \
         the sidecar epoch index would be lossy (symmetric with index_to_epoch)"
    );
    // `idx < N_EPOCHS == 5 <= u8::MAX`, so the conversion is exact for every real `EpochClass`. Use a
    // total `try_from` (no `unwrap`/`panic`, NF-7); the `unwrap_or(u8::MAX)` arm is statically
    // unreachable (the `debug_assert!` above pins the invariant) and a saturating sentinel — NOT a
    // silent map to a VALID index 0 (which would be the asymmetric, lossy inverse of `index_to_epoch`).
    // `index_to_epoch(u8::MAX)` errors cleanly, so even the impossible arm degrades safely.
    u8::try_from(idx).unwrap_or(u8::MAX)
}

/// Map a stored `u8` index back to an [`EpochClass`], erroring (never panicking) on an out-of-range
/// index — the inverse of [`epoch_to_index`] over the FROZEN canonical order.
fn index_to_epoch(index: u8) -> Result<EpochClass, CheckpointError> {
    EpochClass::INDEX_ORDER
        .get(index as usize)
        .copied()
        .ok_or(CheckpointError::EpochIndexOutOfRange { index })
}

/// The canonical sidecar path for a record: `<record_path><CHECKPOINT_SIDECAR_SUFFIX>` (`<rec>.ckpt`).
///
/// Keyed by the record path (the header keyframe cadence lives inside the sidecar's `tick`, D-130);
/// the sidecar is a SEPARATE file from the NDJSON feed (D-124).
#[must_use]
pub fn checkpoint_sidecar_path(record_path: &Path) -> PathBuf {
    let mut s = record_path.as_os_str().to_os_string();
    s.push(CHECKPOINT_SIDECAR_SUFFIX);
    PathBuf::from(s)
}

/// Serialize a checkpoint `resume` to the sidecar file at `path` (`serde_json`), STAMPING it with the
/// source record's PROVENANCE so a later resume can prove the sidecar belongs to THIS record (D-124).
///
/// The sidecar is a SEPARATE file (never inlined into the feed — D-124). `path` should be the sidecar
/// path (e.g. from [`checkpoint_sidecar_path`]); this writes the bytes verbatim. `header` MUST be the
/// header of the record this checkpoint was taken from — its [`Header::reproduce_key`], `seed`, and
/// `n_cells` are baked into the sidecar so [`reproduce_to_tick_via_checkpoint`] can reject a foreign or
/// stale sidecar (the acceleration-only guard). There is NO production caller yet (a reserved seam), so
/// the `header` parameter is added without churn.
///
/// # Errors
///
/// Returns [`CheckpointError::Serde`] if serialization fails (it should not for an in-memory value)
/// and [`CheckpointError::Write`] on an I/O failure.
pub fn write_checkpoint(
    path: &Path,
    header: &Header,
    resume: &ResumePoint,
) -> Result<(), CheckpointError> {
    let provenance = CheckpointProvenance::from_header(header);
    let dto = CheckpointDto {
        tick: resume.tick,
        epoch_index: epoch_to_index(resume.epoch),
        reproduce_key: provenance.reproduce_key,
        seed: provenance.seed,
        n_cells: provenance.n_cells,
        world: resume.world.clone(),
    };
    let bytes = serde_json::to_vec(&dto).map_err(|e| CheckpointError::Serde {
        path: path.display().to_string(),
        detail: e.to_string(),
    })?;
    let mut file = fs::File::create(path).map_err(|source| CheckpointError::Write {
        path: path.display().to_string(),
        source,
    })?;
    file.write_all(&bytes)
        .map_err(|source| CheckpointError::Write {
            path: path.display().to_string(),
            source,
        })
}

/// Read and deserialize a [`Checkpoint`] (the [`ResumePoint`] PLUS its record [`CheckpointProvenance`])
/// from the sidecar file at `path`.
///
/// The provenance is surfaced so the caller can compare it against the target record and resume ONLY
/// from a matching sidecar (the D-124 acceleration-only guard — see
/// [`reproduce_to_tick_via_checkpoint`]).
///
/// Total (NF-7): a missing file, malformed JSON, a length-violating `FixedCap` (the
/// `ages-world` serde impl validates lengths), or an out-of-range epoch index all return a
/// [`CheckpointError`] — never a panic.
///
/// # Errors
///
/// [`CheckpointError::Read`] on I/O failure, [`CheckpointError::Serde`] on a parse failure, or
/// [`CheckpointError::EpochIndexOutOfRange`] for a corrupt epoch index.
pub fn read_checkpoint(path: &Path) -> Result<Checkpoint, CheckpointError> {
    let bytes = fs::read(path).map_err(|source| CheckpointError::Read {
        path: path.display().to_string(),
        source,
    })?;
    let dto: CheckpointDto =
        serde_json::from_slice(&bytes).map_err(|e| CheckpointError::Serde {
            path: path.display().to_string(),
            detail: e.to_string(),
        })?;
    let epoch = index_to_epoch(dto.epoch_index)?;
    Ok(Checkpoint {
        resume: ResumePoint {
            tick: dto.tick,
            world: dto.world,
            epoch,
        },
        provenance: CheckpointProvenance {
            reproduce_key: dto.reproduce_key,
            seed: dto.seed,
            n_cells: dto.n_cells,
        },
    })
}

/// Reproduce a record's history up to `target_tick` into `writer`, ACCELERATED by the record's sidecar
/// checkpoint when one exists at `<record>.ckpt`, is PROVENANCE-MATCHED to this record, and lies
/// at-or-before the target.
///
/// This is the `reproduce_to_tick` ACCELERATION seam (D-124): the run resumes from the sidecar and
/// recomputes only the segment `[checkpoint.tick, target)` ONLY when ALL of (a) the sidecar parses,
/// (b) its stored provenance — `(reproduce_key, seed, n_cells)` — matches the target record's
/// reconstructed header identity, AND (c) its `tick <= target` hold; otherwise it falls back to a
/// genesis prefix run. EITHER WAY the emitted event lines are BYTE-IDENTICAL to a genesis
/// `reproduce_to_tick` to the same target (NF-1, L128) — the checkpoint never changes the result, only
/// skips re-running the prefix.
///
/// A sidecar that is absent OR unreadable OR malformed OR FOREIGN/STALE (provenance mismatch) is treated
/// as "no acceleration available": the run proceeds from genesis (the sidecar is an optimization, never
/// a correctness dependency — so a wrong sidecar can NEVER corrupt the reproduce). A reproduce failure
/// (header/`reproduce_key`/I/O) from the genesis path IS surfaced as an error.
///
/// # Errors
///
/// Returns a [`CheckpointError`] wrapping the underlying [`ReproduceError`] on a reproduce failure.
pub fn reproduce_to_tick_via_checkpoint<W: Write>(
    record_path: &str,
    target_tick: u64,
    writer: &mut FeedWriter<W>,
) -> Result<(), CheckpointError> {
    // Reconstruct THIS record's identity (provenance) from its header line so a sidecar can be proven
    // to belong to it. A `None` here (no/malformed header line) means we cannot trust ANY sidecar →
    // genesis, where `reproduce_to_tick_to_writer`'s own `resolve_record` surfaces the real header
    // error. The reconstructed identity is the acceleration GATE only — it never feeds the run.
    let target = record_provenance(record_path);
    let sidecar = checkpoint_sidecar_path(Path::new(record_path));
    // Attempt the read directly (no `exists()` pre-check — a missing file already yields a
    // `CheckpointError` → `None`, so the pre-check was a redundant double-stat + TOCTOU race). A
    // readable, PROVENANCE-MATCHED, in-range checkpoint accelerates; ANY problem degrades to genesis
    // (the result is byte-identical either way — the sidecar is pure acceleration).
    let resume = read_checkpoint(&sidecar)
        .ok()
        .filter(|ckpt| target.is_some_and(|t| ckpt.provenance == t))
        .map(|ckpt| ckpt.resume);
    reproduce_to_tick_to_writer(record_path, DEFAULT_STEPS, target_tick, resume, writer)
        .map_err(CheckpointError::from)
}

/// Reconstruct a record's identity provenance — `(reproduce_key, seed, n_cells)` — from its leading
/// header line, for the acceleration-gate comparison ONLY (it never feeds the reproduced run, which
/// re-resolves the header itself). Returns `None` on any read / missing-header / malformed-field
/// failure so the caller degrades to a genesis reproduce (where the real error surfaces).
///
/// The record's `(seed, n_cells, n_steps, constants_profile)` are read from the flat header line and
/// expanded through the SAME public [`header_for`] the reproduce path uses, so the resulting
/// `reproduce_key` matches `resolve_record`'s reconstruction by construction (NF-6). `n_steps` /
/// `constants_profile` are NOT identity axes (they do not move `reproduce_key`/`seed`/`n_cells`), so a
/// missing optional field simply falls back exactly as the reproduce path does.
fn record_provenance(record_path: &str) -> Option<CheckpointProvenance> {
    let text = fs::read_to_string(record_path).ok()?;
    let header_line = text.lines().next()?;
    let seed = scan_u64(header_line, "seed")?;
    let n_cells = u32::try_from(scan_u64(header_line, "n_cells")?).ok()?;
    let n_steps = scan_u64(header_line, "n_steps").unwrap_or(DEFAULT_STEPS);
    let profile = scan_u64(header_line, "constants_profile")
        .and_then(|v| u16::try_from(v).ok())
        .map_or(ConstantsProfile::Default, ConstantsProfile::from_tag);
    let header = header_for(seed, Some(n_cells), n_steps, profile);
    Some(CheckpointProvenance::from_header(&header))
}

/// Scan a `"key":<digits>` unsigned-integer field out of a flat JSON object line (std-only — D-003,
/// mirrors `reproduce::scan_u64`). Tolerates OPTIONAL whitespace around the `:` and matches only the
/// EXACT quoted key (so `"n_cells"` does not collide with a longer key containing it). Total / no-panic:
/// returns `None` if the key is absent, the colon is missing, or no decimal digits follow.
fn scan_u64(line: &str, key: &str) -> Option<u64> {
    let needle = format!("\"{key}\"");
    let start = line.find(&needle)? + needle.len();
    let after_colon = line[start..].trim_start().strip_prefix(':')?;
    let digits: String = after_colon
        .chars()
        .skip_while(|c| c.is_whitespace())
        .take_while(char::is_ascii_digit)
        .collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse::<u64>().ok()
}

#[cfg(test)]
// Test-only: `expect`/`unwrap` are the standard round-trip-test idiom; the crate's
// `#![deny(clippy::expect_used, clippy::unwrap_used)]` posture targets production code (cf. the repo
// test convention in edge/src/writer.rs).
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_schedule::EpochClass;
    use ages_world::WorldState;
    use std::path::Path;

    fn tmp_path(name: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        // Disambiguate per-process to avoid cross-test collisions.
        p.push(format!("ages_ckpt_{}_{name}", std::process::id()));
        p
    }

    #[test]
    fn sidecar_path_appends_ckpt_suffix() {
        let p = checkpoint_sidecar_path(Path::new("/tmp/run.ndjson"));
        assert_eq!(p, PathBuf::from("/tmp/run.ndjson.ckpt"));
    }

    #[test]
    fn epoch_index_round_trips_over_all_classes() {
        for epoch in EpochClass::INDEX_ORDER {
            let idx = epoch_to_index(epoch);
            let back = index_to_epoch(idx).expect("in-range index");
            assert_eq!(epoch, back, "epoch index round-trips losslessly");
        }
    }

    #[test]
    fn out_of_range_epoch_index_errors_not_panics() {
        let res = index_to_epoch(200);
        assert!(matches!(
            res,
            Err(CheckpointError::EpochIndexOutOfRange { index: 200 })
        ));
    }

    /// A SMALL cell count for the in-file run/reproduce tests (perf, not a constants change) — mirrors
    /// `run::tests::TEST_CELLS`. Determinism (NF-1) holds at any fixed count.
    const TEST_CELLS: u32 = 16;

    /// Write a fresh genesis record to a temp file and return its path — the test record the sidecar
    /// helpers resolve. Mirrors `reproduce::tests::write_record`.
    fn write_record(seed: u64, cells: u32, steps: u64, tag: &str) -> PathBuf {
        let bytes = crate::run::run_to_bytes(seed, Some(cells), steps, ConstantsProfile::Default)
            .expect("run a tiny record");
        let path = tmp_path(&format!("{tag}.ndjson"));
        fs::write(&path, &bytes).expect("seed record file");
        path
    }

    /// The GENESIS-equivalent `ResumePoint` for a record's header —
    /// `{tick: 0, world: WorldState::from_header(header), epoch: SterileQuiescent}`, the exact
    /// `(world, epoch, tick)` the run loop seeds when `resume == None` (the run `kernel`). Resuming from
    /// THIS checkpoint is byte-identical to a genesis run, so a sidecar built from it accelerates
    /// correctly (acceleration-only) while being constructible from PUBLIC APIs alone — no need to
    /// capture a mid-run snapshot through the private observer seam. (The provenance guard the tests
    /// prove is independent of the resume tick.)
    fn genesis_resume(header: &Header) -> ResumePoint {
        ResumePoint {
            tick: 0,
            world: WorldState::from_header(header),
            epoch: EpochClass::SterileQuiescent,
        }
    }

    #[test]
    fn resume_point_round_trips_through_the_sidecar() {
        // A small populated world (2 cells, 1 civ) exercises the full serde payload + the FixedCap /
        // TraitVec / Arc / Stock paths through `ages-world`'s checkpoint serde. The provenance header
        // is built with a MATCHING n_cells so the stamped (reproduce_key, seed, n_cells) is coherent.
        let world = WorldState::with_dims(2, 1);
        let resume = ResumePoint {
            tick: 42,
            world: world.clone(),
            epoch: EpochClass::BiosphericActive,
        };
        let header = header_for(7, Some(2), DEFAULT_STEPS, ConstantsProfile::Default);
        let path = tmp_path("roundtrip.ckpt");
        write_checkpoint(&path, &header, &resume).expect("write sidecar");
        let back = read_checkpoint(&path).expect("read sidecar");
        let _ = fs::remove_file(&path);

        assert_eq!(back.resume.tick, 42);
        assert_eq!(back.resume.epoch, EpochClass::BiosphericActive);
        // WorldState derives PartialEq; the deserialized world equals the original VALUE (L128).
        assert_eq!(
            back.resume.world, world,
            "WorldState round-trips serialize→deserialize to an equal value"
        );
        // The provenance round-trips too — it is the record identity the resume gate compares.
        assert_eq!(back.provenance, CheckpointProvenance::from_header(&header));
        assert_eq!(back.provenance.seed, 7);
        assert_eq!(back.provenance.n_cells, 2);
    }

    #[test]
    fn read_checkpoint_rejects_malformed_json() {
        let path = tmp_path("malformed.ckpt");
        fs::write(&path, b"{not valid json").expect("seed malformed file");
        let res = read_checkpoint(&path);
        let _ = fs::remove_file(&path);
        assert!(matches!(res, Err(CheckpointError::Serde { .. })));
    }

    #[test]
    fn read_checkpoint_missing_file_is_read_error() {
        let path = tmp_path("does_not_exist.ckpt");
        let _ = fs::remove_file(&path);
        let res = read_checkpoint(&path);
        assert!(matches!(res, Err(CheckpointError::Read { .. })));
    }

    #[test]
    fn record_provenance_matches_the_records_reconstructed_header() {
        // The acceleration gate's provenance is exactly what the reproduce path would reconstruct for
        // the SAME record — the `(reproduce_key, seed, n_cells)` triple the sidecar must match.
        let path = write_record(0x1234, TEST_CELLS, 4, "prov");
        let prov =
            record_provenance(&path.to_string_lossy()).expect("provenance from a real record");
        let _ = fs::remove_file(&path);
        let header = header_for(0x1234, Some(TEST_CELLS), 4, ConstantsProfile::Default);
        assert_eq!(prov, CheckpointProvenance::from_header(&header));
        assert_eq!(prov.seed, 0x1234);
        assert_eq!(prov.n_cells, TEST_CELLS);
    }

    #[test]
    fn matching_sidecar_accelerates_byte_identically_to_genesis() {
        // ACCELERATION-ONLY (D-124 / NF-1): a sidecar built from THIS record (matching provenance, tick
        // 0 ⇒ genesis-equivalent state) resumes correctly — `reproduce_to_tick_via_checkpoint` emits
        // bytes BYTE-IDENTICAL to the genesis `reproduce_to_tick` for the same record + target. The
        // sidecar accelerated without changing the result.
        const TARGET: u64 = 8;
        let seed = 0xA11C;
        let record = write_record(seed, TEST_CELLS, 16, "accel");
        let record_str = record.to_string_lossy().to_string();
        let header = header_for(seed, Some(TEST_CELLS), 16, ConstantsProfile::Default);

        // Write a MATCHING sidecar (genesis-equivalent resume) at the canonical sidecar path.
        let sidecar = checkpoint_sidecar_path(&record);
        write_checkpoint(&sidecar, &header, &genesis_resume(&header))
            .expect("write matching sidecar");

        let mut accel_w = FeedWriter::new(Vec::<u8>::new());
        reproduce_to_tick_via_checkpoint(&record_str, TARGET, &mut accel_w)
            .expect("accelerated reproduce");
        let accelerated = accel_w.into_inner();

        let genesis = crate::reproduce::reproduce_to_tick(&record_str, TARGET)
            .expect("genesis reproduce_to_tick");

        let _ = fs::remove_file(&record);
        let _ = fs::remove_file(&sidecar);
        assert_eq!(
            accelerated, genesis,
            "a matching sidecar accelerates byte-identically to genesis (acceleration-only)"
        );
    }

    #[test]
    fn foreign_sidecar_is_rejected_and_degrades_to_genesis() {
        // PROVENANCE GUARD (D-124): a sidecar written for record A (one seed/cells) MUST be REJECTED
        // when found next to record B (a different seed AND a different n_cells) — the resume degrades
        // to genesis so the foreign sidecar does NOT corrupt B's reproduce. Assert
        // `reproduce_to_tick_via_checkpoint` for B equals the genesis `reproduce_to_tick` for B,
        // byte-for-byte, EVEN THOUGH a foreign `.ckpt` sits next to B.
        const TARGET: u64 = 8;
        // Record A — the foreign source. Its header (different seed AND cells) stamps the sidecar.
        let header_a = header_for(0xAAAA, Some(TEST_CELLS), 16, ConstantsProfile::Default);
        let resume_a = genesis_resume(&header_a);

        // Record B — the victim. Different seed, different n_cells.
        let seed_b = 0xBBBB;
        let cells_b = TEST_CELLS + 1;
        let record_b = write_record(seed_b, cells_b, 16, "victim");
        let record_b_str = record_b.to_string_lossy().to_string();

        // Plant A's sidecar at B's canonical sidecar path (a stale/foreign `.ckpt`).
        let sidecar_b = checkpoint_sidecar_path(&record_b);
        write_checkpoint(&sidecar_b, &header_a, &resume_a).expect("plant foreign sidecar");

        let mut via_w = FeedWriter::new(Vec::<u8>::new());
        reproduce_to_tick_via_checkpoint(&record_b_str, TARGET, &mut via_w)
            .expect("reproduce B with a foreign sidecar present");
        let via = via_w.into_inner();

        let genesis_b = crate::reproduce::reproduce_to_tick(&record_b_str, TARGET)
            .expect("genesis reproduce_to_tick for B");

        let _ = fs::remove_file(&record_b);
        let _ = fs::remove_file(&sidecar_b);
        assert_eq!(
            via, genesis_b,
            "a foreign sidecar is rejected (degrade to genesis) — B's reproduce is uncorrupted (NF-1)"
        );
    }

    #[test]
    fn sidecar_with_mismatched_n_cells_is_rejected() {
        // The `reproduce_key` does NOT cover `n_cells`, so a sidecar whose ONLY difference is the grid
        // dim must STILL be rejected (the n_cells provenance leg). Same seed + profile, different cells.
        const TARGET: u64 = 6;
        let seed = 0x00C0_FFEE;
        // Source header at one n_cells; victim record at another (same seed).
        let header_src = header_for(seed, Some(TEST_CELLS), 12, ConstantsProfile::Default);
        let record = write_record(seed, TEST_CELLS + 2, 12, "ncells");
        let record_str = record.to_string_lossy().to_string();

        let sidecar = checkpoint_sidecar_path(&record);
        write_checkpoint(&sidecar, &header_src, &genesis_resume(&header_src))
            .expect("plant n_cells-mismatched sidecar");

        let mut via_w = FeedWriter::new(Vec::<u8>::new());
        reproduce_to_tick_via_checkpoint(&record_str, TARGET, &mut via_w)
            .expect("reproduce with n_cells-mismatched sidecar");
        let via = via_w.into_inner();
        let genesis = crate::reproduce::reproduce_to_tick(&record_str, TARGET)
            .expect("genesis reproduce_to_tick");

        let _ = fs::remove_file(&record);
        let _ = fs::remove_file(&sidecar);
        assert_eq!(
            via, genesis,
            "an n_cells-mismatched sidecar is rejected even though reproduce_key matches"
        );
    }

    #[test]
    fn absent_sidecar_falls_back_to_genesis() {
        // No sidecar at all: the read fails → degrade to genesis, byte-identical (the redundant
        // `exists()` pre-check is gone; a missing file already yields `None`). No TOCTOU window.
        const TARGET: u64 = 5;
        let seed = 0xD00D;
        let record = write_record(seed, TEST_CELLS, 10, "absent");
        let record_str = record.to_string_lossy().to_string();
        let sidecar = checkpoint_sidecar_path(&record);
        let _ = fs::remove_file(&sidecar); // ensure absent

        let mut via_w = FeedWriter::new(Vec::<u8>::new());
        reproduce_to_tick_via_checkpoint(&record_str, TARGET, &mut via_w)
            .expect("reproduce with no sidecar");
        let via = via_w.into_inner();
        let genesis = crate::reproduce::reproduce_to_tick(&record_str, TARGET)
            .expect("genesis reproduce_to_tick");

        let _ = fs::remove_file(&record);
        assert_eq!(
            via, genesis,
            "an absent sidecar degrades to genesis byte-identically"
        );
    }
}
