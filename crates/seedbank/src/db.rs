//! The persistent seed→outcome database (roadmap #12): an in-memory table keyed on
//! [`SeedKey`] with a query API (lookup-verdict, draw-good-at-tier, is-known-bad, coverage) and a
//! hand-rolled, `std`-only VERSIONED line format for on-disk persistence.
//!
//! The file format is deliberately a flat, append-friendly tab-separated text file (NOT JSON), so the
//! resumable background scan (roadmap #13) can append one row at a time and this crate stays free of any
//! external crate (D-003 — which in turn lets the serde-free CLI depend on it for the #8 gate):
//!
//! ```text
//! ages-seedbank<TAB>2
//! <seed><TAB><cells><TAB><steps><TAB><constants_fp><TAB><build_platform_fp><TAB><tier><TAB><peak_n_civ>
//! ...
//! ```
//!
//! Format v2 added `build_platform_fp` (the per-build/platform identity — see [`crate::SeedKey`]) so a
//! shared DB only ever matches rows scanned on the same CPU/build; a v1 file (no platform column) is
//! rejected rather than silently mis-keyed.
//!
//! The header line pins the format version; a row whose fields don't parse (or an unknown tier label)
//! is a hard error, not a silent drop, so corruption is visible.

use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::path::Path;

use crate::outcome::{OutcomeTier, SeedKey, SeedRecord};

/// The on-disk format version (the first token on the header line).
const FORMAT_TAG: &str = "ages-seedbank";
const FORMAT_VERSION: u32 = 2;

/// A load/save error — either an I/O failure or a malformed DB file (with a line number).
#[derive(Debug)]
pub enum DbError {
    /// Underlying filesystem I/O failed.
    Io(std::io::Error),
    /// The file is not a valid seedbank file (bad header / row), with a human-readable reason.
    Parse(String),
}

impl fmt::Display for DbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DbError::Io(e) => write!(f, "seedbank I/O error: {e}"),
            DbError::Parse(m) => write!(f, "seedbank parse error: {m}"),
        }
    }
}

impl std::error::Error for DbError {}

impl From<std::io::Error> for DbError {
    fn from(e: std::io::Error) -> Self {
        DbError::Io(e)
    }
}

/// Coverage of the DB for one `(cells, steps, constants_fp)` slice — surfaced to the settings panel so
/// the user can see how much of the space has been scanned (roadmap #14).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Coverage {
    /// Rows scanned in this slice.
    pub scanned: u64,
    /// Of those, how many bear life (rank ≥ 1: microbial or civ).
    pub life: u64,
    /// Of those, how many reached a civilization (rank 2).
    pub civ: u64,
}

/// The seed→outcome database: an upsert map keyed on the full config key.
#[derive(Clone, Debug, Default)]
pub struct SeedDb {
    rows: HashMap<SeedKey, SeedRecord>,
}

impl SeedDb {
    /// An empty DB.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of stored rows.
    #[must_use]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Whether the DB holds no rows.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Insert or replace a row (the latest scan of a key wins — a re-scan under the same fingerprint is
    /// deterministic, so replacing is a no-op on the value; under a NEW fingerprint the key differs).
    pub fn upsert(&mut self, record: SeedRecord) {
        self.rows.insert(record.key, record);
    }

    /// Look up the stored verdict for a config key (`None` if never scanned) — the lookup-verdict query.
    #[must_use]
    pub fn lookup(&self, key: &SeedKey) -> Option<&SeedRecord> {
        self.rows.get(key)
    }

    /// Whether a config is KNOWN-BAD: scanned AND lifeless (so "Generate random" can skip it). A key
    /// that was never scanned is NOT known-bad (it is unknown).
    #[must_use]
    pub fn is_known_bad(&self, key: &SeedKey) -> bool {
        self.rows.get(key).is_some_and(|r| r.tier.is_bad())
    }

    /// Every scanned seed at `(cells, steps, constants_fp, build_platform_fp)` whose outcome rank is at
    /// least `min_rank`
    /// (1 = life-bearing, 2 = civ), sorted ascending by peak `n_civ` then seed so the result is
    /// DETERMINISTIC (the caller picks one — e.g. the richest, or a seeded-random pick). This is the
    /// draw-good-at-tier query; "good" is the `min_rank` THRESHOLD, chosen here at query time.
    #[must_use]
    pub fn good_seeds(
        &self,
        cells: u32,
        steps: u64,
        constants_fp: u64,
        build_platform_fp: u64,
        min_rank: u8,
    ) -> Vec<SeedRecord> {
        let mut out: Vec<SeedRecord> = self
            .rows
            .values()
            .filter(|r| {
                r.key.cells == cells
                    && r.key.steps == steps
                    && r.key.constants_fp == constants_fp
                    && r.key.build_platform_fp == build_platform_fp
                    && r.tier.achievement_rank() >= min_rank
            })
            .copied()
            .collect();
        out.sort_by(|a, b| {
            a.peak_n_civ
                .cmp(&b.peak_n_civ)
                .then(a.key.seed.cmp(&b.key.seed))
        });
        out
    }

    /// Coverage of the `(cells, steps, constants_fp, build_platform_fp)` slice (roadmap #14 settings
    /// panel). The platform fingerprint is part of the slice so coverage reflects only rows THIS build
    /// can actually reproduce — a foreign-platform row is not counted as covered here.
    #[must_use]
    pub fn coverage(
        &self,
        cells: u32,
        steps: u64,
        constants_fp: u64,
        build_platform_fp: u64,
    ) -> Coverage {
        let mut c = Coverage::default();
        for r in self.rows.values() {
            if r.key.cells == cells
                && r.key.steps == steps
                && r.key.constants_fp == constants_fp
                && r.key.build_platform_fp == build_platform_fp
            {
                c.scanned += 1;
                if r.tier.achievement_rank() >= 1 {
                    c.life += 1;
                }
                if r.tier.achievement_rank() >= 2 {
                    c.civ += 1;
                }
            }
        }
        c
    }

    /// Iterate all stored rows (unordered).
    pub fn iter(&self) -> impl Iterator<Item = &SeedRecord> {
        self.rows.values()
    }

    // ---- Persistence (std-only versioned line format) ------------------------------------------

    /// Serialize the DB to the versioned line format. Rows are sorted by key so the output is
    /// deterministic (byte-stable across runs — friendly to diffs and content hashing).
    #[must_use]
    pub fn to_string_format(&self) -> String {
        let mut rows: Vec<&SeedRecord> = self.rows.values().collect();
        rows.sort_by(|a, b| {
            (
                a.key.build_platform_fp,
                a.key.constants_fp,
                a.key.cells,
                a.key.steps,
                a.key.seed,
            )
                .cmp(&(
                    b.key.build_platform_fp,
                    b.key.constants_fp,
                    b.key.cells,
                    b.key.steps,
                    b.key.seed,
                ))
        });
        let mut s = format!("{FORMAT_TAG}\t{FORMAT_VERSION}\n");
        for r in rows {
            s.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                r.key.seed,
                r.key.cells,
                r.key.steps,
                r.key.constants_fp,
                r.key.build_platform_fp,
                r.tier.label(),
                r.peak_n_civ,
            ));
        }
        s
    }

    /// Parse a DB from the versioned line format. A malformed header or row is a hard [`DbError::Parse`]
    /// (with a line number) — corruption is visible, never silently dropped.
    pub fn from_str_format(text: &str) -> Result<Self, DbError> {
        let mut lines = text.lines();
        let header = lines
            .next()
            .ok_or_else(|| DbError::Parse("empty file (no header line)".to_string()))?;
        let mut htok = header.split('\t');
        let tag = htok.next().unwrap_or("");
        let ver = htok.next().unwrap_or("");
        if tag != FORMAT_TAG {
            return Err(DbError::Parse(format!(
                "bad header tag {tag:?} (expected {FORMAT_TAG:?})"
            )));
        }
        let ver: u32 = ver
            .parse()
            .map_err(|_| DbError::Parse(format!("bad format version {ver:?}")))?;
        if ver != FORMAT_VERSION {
            return Err(DbError::Parse(format!(
                "unsupported format version {ver} (this build reads {FORMAT_VERSION})"
            )));
        }
        let mut db = SeedDb::new();
        for (i, line) in lines.enumerate() {
            let lineno = i + 2; // 1-based, header is line 1
            if line.trim().is_empty() {
                continue;
            }
            let record = parse_row(line, lineno)?;
            db.upsert(record);
        }
        Ok(db)
    }

    /// Load a DB from a file (a missing file is an empty DB — the first-run / fresh-scan case).
    pub fn load(path: &Path) -> Result<Self, DbError> {
        match fs::read_to_string(path) {
            Ok(text) => Self::from_str_format(&text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::new()),
            Err(e) => Err(DbError::Io(e)),
        }
    }

    /// Atomically save the DB to a file (write to a temp sibling, then rename — no torn file on crash).
    pub fn save(&self, path: &Path) -> Result<(), DbError> {
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, self.to_string_format())?;
        fs::rename(&tmp, path)?;
        Ok(())
    }
}

/// Parse one tab-separated data row into a [`SeedRecord`].
fn parse_row(line: &str, lineno: usize) -> Result<SeedRecord, DbError> {
    let f: Vec<&str> = line.split('\t').collect();
    if f.len() != 7 {
        return Err(DbError::Parse(format!(
            "line {lineno}: expected 7 tab-separated fields, found {}",
            f.len()
        )));
    }
    let bad = |what: &str| DbError::Parse(format!("line {lineno}: bad {what}"));
    let seed: u64 = f[0].parse().map_err(|_| bad("seed"))?;
    let cells: u32 = f[1].parse().map_err(|_| bad("cells"))?;
    let steps: u64 = f[2].parse().map_err(|_| bad("steps"))?;
    let fp: u64 = f[3].parse().map_err(|_| bad("constants_fp"))?;
    let build_platform_fp: u64 = f[4].parse().map_err(|_| bad("build_platform_fp"))?;
    let tier =
        OutcomeTier::from_label(f[5]).ok_or_else(|| bad(&format!("tier label {:?}", f[5])))?;
    let peak_n_civ: u32 = f[6].parse().map_err(|_| bad("peak_n_civ"))?;
    Ok(SeedRecord::new(
        SeedKey::new(seed, cells, steps, fp, build_platform_fp),
        tier,
        peak_n_civ,
    ))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    // A fixed non-zero platform fingerprint for the test slice (the real value is caller-supplied).
    const PLAT: u64 = 0x50;

    fn rec(seed: u64, tier: OutcomeTier, peak: u32) -> SeedRecord {
        SeedRecord::new(SeedKey::new(seed, 1024, 192, 0xABCD, PLAT), tier, peak)
    }

    #[test]
    fn upsert_lookup_and_known_bad() {
        let mut db = SeedDb::new();
        db.upsert(rec(1, OutcomeTier::Frozen, 0));
        db.upsert(rec(2, OutcomeTier::Civ, 5));
        assert_eq!(db.len(), 2);
        assert_eq!(
            db.lookup(&SeedKey::new(2, 1024, 192, 0xABCD, PLAT))
                .unwrap()
                .peak_n_civ,
            5
        );
        assert!(db.is_known_bad(&SeedKey::new(1, 1024, 192, 0xABCD, PLAT)));
        assert!(!db.is_known_bad(&SeedKey::new(2, 1024, 192, 0xABCD, PLAT)));
        // An unscanned key is unknown, not known-bad.
        assert!(!db.is_known_bad(&SeedKey::new(99, 1024, 192, 0xABCD, PLAT)));
        // The SAME seed/constants under a DIFFERENT platform fingerprint is a distinct, unknown key.
        assert!(!db.is_known_bad(&SeedKey::new(1, 1024, 192, 0xABCD, 0x99)));
    }

    #[test]
    fn good_seeds_thresholds_and_ordering() {
        let mut db = SeedDb::new();
        db.upsert(rec(1, OutcomeTier::Frozen, 0));
        db.upsert(rec(2, OutcomeTier::Microbial, 0));
        db.upsert(rec(3, OutcomeTier::Civ, 2));
        db.upsert(rec(4, OutcomeTier::Civ, 9));
        // rank ≥ 1 = life-bearing: seeds 2,3,4.
        let life = db.good_seeds(1024, 192, 0xABCD, PLAT, 1);
        assert_eq!(
            life.iter().map(|r| r.key.seed).collect::<Vec<_>>(),
            vec![2, 3, 4]
        );
        // rank ≥ 2 = civ only, sorted by peak_n_civ asc: seed 3 (2 civs) then 4 (9 civs).
        let civ = db.good_seeds(1024, 192, 0xABCD, PLAT, 2);
        assert_eq!(
            civ.iter().map(|r| r.key.seed).collect::<Vec<_>>(),
            vec![3, 4]
        );
        // A different constants fingerprint slice is empty (staleness isolation).
        assert!(db.good_seeds(1024, 192, 0x9999, PLAT, 1).is_empty());
        // A different PLATFORM fingerprint slice is also empty (cross-platform isolation).
        assert!(db.good_seeds(1024, 192, 0xABCD, 0x99, 1).is_empty());
    }

    #[test]
    fn coverage_counts_life_and_civ() {
        let mut db = SeedDb::new();
        db.upsert(rec(1, OutcomeTier::Dead, 0));
        db.upsert(rec(2, OutcomeTier::Microbial, 0));
        db.upsert(rec(3, OutcomeTier::Civ, 3));
        let c = db.coverage(1024, 192, 0xABCD, PLAT);
        assert_eq!(
            c,
            Coverage {
                scanned: 3,
                life: 2,
                civ: 1
            }
        );
        // A foreign-platform slice covers nothing (rows are invisible to another build).
        assert_eq!(db.coverage(1024, 192, 0xABCD, 0x99), Coverage::default());
    }

    #[test]
    fn format_round_trips() {
        let mut db = SeedDb::new();
        db.upsert(rec(7, OutcomeTier::Civ, 12));
        db.upsert(rec(8, OutcomeTier::Boiled, 0));
        db.upsert(SeedRecord::new(
            SeedKey::new(9, 256, 96, 0xFF, PLAT),
            OutcomeTier::Microbial,
            0,
        ));
        let text = db.to_string_format();
        let back = SeedDb::from_str_format(&text).unwrap();
        assert_eq!(back.len(), 3);
        // Serialization is deterministic (byte-stable) across repeats.
        assert_eq!(db.to_string_format(), back.to_string_format());
        assert_eq!(
            back.lookup(&SeedKey::new(7, 1024, 192, 0xABCD, PLAT))
                .unwrap()
                .tier,
            OutcomeTier::Civ
        );
    }

    #[test]
    fn rejects_bad_header_and_rows() {
        assert!(SeedDb::from_str_format("").is_err());
        assert!(SeedDb::from_str_format("wrong-tag\t2\n").is_err());
        assert!(SeedDb::from_str_format("ages-seedbank\t999\n").is_err());
        // A v1 file (6-column rows, no platform fp) is rejected — the version gate catches it first.
        assert!(SeedDb::from_str_format("ages-seedbank\t1\n1\t2\t3\t4\tciv\t0\n").is_err());
        assert!(SeedDb::from_str_format("ages-seedbank\t2\n1\t2\t3\n").is_err()); // too few fields
        assert!(SeedDb::from_str_format("ages-seedbank\t2\n1\t2\t3\t4\t5\tbogus\t0\n").is_err());
        // bad tier
    }

    #[test]
    fn load_missing_file_is_empty_db() {
        let db = SeedDb::load(Path::new("/nonexistent/definitely/missing.seedbank")).unwrap();
        assert!(db.is_empty());
    }
}
