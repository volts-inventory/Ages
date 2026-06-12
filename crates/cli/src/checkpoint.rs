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

use ages_schedule::EpochClass;
use ages_world::WorldState;
use serde::{Deserialize, Serialize};

use ages_edge::FeedWriter;

use crate::reproduce::{reproduce_to_tick_to_writer, ReproduceError};
use crate::run::{ResumePoint, DEFAULT_STEPS};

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

/// The on-disk sidecar payload — a flat, serde-derivable mirror of [`ResumePoint`].
///
/// `epoch_index` is the canonical [`EpochClass::index`] `u8`; the `world` carries the full committed
/// [`WorldState`] (the multi-MB payload, serializable behind `ages-world/checkpoint`).
#[derive(Serialize, Deserialize)]
struct CheckpointDto {
    /// The macro-tick at which the committed state holds (the next step executes AT this tick).
    tick: u64,
    /// The committed epoch going INTO `tick`, stored as its canonical `0..N_EPOCHS` index.
    epoch_index: u8,
    /// The full committed world at `tick`.
    world: WorldState,
}

/// Map an [`EpochClass`] to its canonical stable `u8` index for the sidecar (total, FROZEN order).
fn epoch_to_index(epoch: EpochClass) -> u8 {
    // `index()` returns `0..N_EPOCHS` (== 5); it fits in a `u8` by construction.
    // `try_from` cannot fail for these values, but stay total (NF-7): clamp via `unwrap_or` is
    // disallowed — instead saturate through `u8::try_from`, defaulting to 0 only on the impossible
    // overflow (kept explicit rather than asserting).
    u8::try_from(epoch.index()).unwrap_or(0)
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

/// Serialize `resume` to the sidecar file at `path` (`serde_json`).
///
/// The sidecar is a SEPARATE file (never inlined into the feed — D-124). `path` should be the sidecar
/// path (e.g. from [`checkpoint_sidecar_path`]); this writes the bytes verbatim.
///
/// # Errors
///
/// Returns [`CheckpointError::Serde`] if serialization fails (it should not for an in-memory value)
/// and [`CheckpointError::Write`] on an I/O failure.
pub fn write_checkpoint(path: &Path, resume: &ResumePoint) -> Result<(), CheckpointError> {
    let dto = CheckpointDto {
        tick: resume.tick,
        epoch_index: epoch_to_index(resume.epoch),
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

/// Read and deserialize a [`ResumePoint`] from the sidecar file at `path`.
///
/// Total (NF-7): a missing file, malformed JSON, a length-violating `FixedCap` (the
/// `ages-world` serde impl validates lengths), or an out-of-range epoch index all return a
/// [`CheckpointError`] — never a panic.
///
/// # Errors
///
/// [`CheckpointError::Read`] on I/O failure, [`CheckpointError::Serde`] on a parse failure, or
/// [`CheckpointError::EpochIndexOutOfRange`] for a corrupt epoch index.
pub fn read_checkpoint(path: &Path) -> Result<ResumePoint, CheckpointError> {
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
    Ok(ResumePoint {
        tick: dto.tick,
        world: dto.world,
        epoch,
    })
}

/// Reproduce a record's history up to `target_tick` into `writer`, ACCELERATED by the record's sidecar
/// checkpoint when one exists at `<record>.ckpt` and lies at-or-before the target.
///
/// This is the `reproduce_to_tick` ACCELERATION seam (D-124): if a sidecar checkpoint
/// `(tick ≤ target)` is present and readable, the run resumes from it and recomputes only the segment
/// `[checkpoint.tick, target)`; otherwise it falls back to a genesis prefix run. EITHER WAY the emitted
/// event lines are BYTE-IDENTICAL to a genesis `reproduce_to_tick` to the same target (NF-1, L128) —
/// the checkpoint never changes the result, only skips re-running the prefix.
///
/// A sidecar that is absent OR unreadable OR malformed is treated as "no acceleration available": the
/// run proceeds from genesis (the sidecar is an optimization, never a correctness dependency). A
/// reproduce failure (header/`reproduce_key`/I/O) IS surfaced as an error.
///
/// # Errors
///
/// Returns a [`CheckpointError`] wrapping the underlying [`ReproduceError`] on a reproduce failure.
pub fn reproduce_to_tick_via_checkpoint<W: Write>(
    record_path: &str,
    target_tick: u64,
    writer: &mut FeedWriter<W>,
) -> Result<(), CheckpointError> {
    let sidecar = checkpoint_sidecar_path(Path::new(record_path));
    // A readable, in-range checkpoint accelerates; any sidecar problem degrades gracefully to genesis
    // (the result is identical either way — the sidecar is pure acceleration).
    let checkpoint = if sidecar.exists() {
        read_checkpoint(&sidecar).ok()
    } else {
        None
    };
    reproduce_to_tick_to_writer(record_path, DEFAULT_STEPS, target_tick, checkpoint, writer)
        .map_err(CheckpointError::from)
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

    #[test]
    fn resume_point_round_trips_through_the_sidecar() {
        // A small populated world (2 cells, 1 civ) exercises the full serde payload + the FixedCap /
        // TraitVec / Arc / Stock paths through `ages-world`'s checkpoint serde.
        let world = WorldState::with_dims(2, 1);
        let resume = ResumePoint {
            tick: 42,
            world: world.clone(),
            epoch: EpochClass::BiosphericActive,
        };
        let path = tmp_path("roundtrip.ckpt");
        write_checkpoint(&path, &resume).expect("write sidecar");
        let back = read_checkpoint(&path).expect("read sidecar");
        let _ = fs::remove_file(&path);

        assert_eq!(back.tick, 42);
        assert_eq!(back.epoch, EpochClass::BiosphericActive);
        // WorldState derives PartialEq; the deserialized world equals the original VALUE (L128).
        assert_eq!(
            back.world, world,
            "WorldState round-trips serialize→deserialize to an equal value"
        );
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
}
