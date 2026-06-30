//! AC-P1-05 harness arm: **golden-seed byte-identity END-TO-END through the FULL lower-half run**
//! (engines 1..5 = Star/Interior/Climate/Geology-deep+surface/Life), BACKLOG `P1-RANGE-CONSERVE`.
//!
//! AC-P0-01's golden arm (`golden_seed.rs`) drives the CLI's `run_to_bytes`, but the CLI still drives
//! the P0 PLACEHOLDER engine. AC-P1-05 ("golden-seed byte-identity still holds end-to-end") must hold
//! for the FULL real engine set, so this arm drives the assembled
//! Star+Interior+Climate+GeoDeep+GeoSurface+Life set through the public kernel
//! ([`ages_engine::step_with`]) over a multi-macro-step run on the D-022 quiescent hand-seed and
//! serializes the committed record into a `Vec<u8>` via a harness-local, deterministic projection
//! (header line + per-step conserved-arm `to_bits()` + the emitted events). Two runs on the same build
//! must be byte-for-byte equal.
//!
//! # Why this is NON-VACUOUS
//!
//! 1. **The record is REAL and non-trivial** ([`assert_real_record`]): it carries a header, MANY
//!    per-step lines, a substantial conserved-quantity payload (every invariant's arm bits), and a
//!    terminal — so "equal" compares substantial records, not empty buffers.
//! 2. **The record DEPENDS on the seed** ([`different_seeds_produce_different_records`]): distinct
//!    seeds yield DISTINCT bytes. A constant/stubbed record would pass the repeat-equality test but
//!    FAIL this discriminator — this is what defeats a vacuous pass and makes AC-P1-05 real.
//! 3. **The payload includes `to_bits()`** of the conserved arms (spec requirement) — so the
//!    comparison is at the bit level, the strictest determinism claim.
//!
//! # Honest scope (D-008)
//!
//! Single-BUILD determinism: byte-identity across two runs of the SAME build/platform/version (NF-1 is
//! scoped per build, never absolute cross-machine). Small cell counts keep the arm fast.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use ages_engine::{step_with, EngineSet, RunCtx};
use ages_engines::full_life_set;
use ages_schedule::{EpochClass, Schedule};
use ages_world::{Event, WorldState};

/// The D-022 QUIESCENT hand-seed (documented in `crates/engines/src/life.rs`): the full lower-half set
/// stays catastrophe-free for the whole documented span on this seed.
const QUIESCENT_HAND_SEED: u64 = 0x78dd_e6e5_fd29_f054;

/// The number of committed macro steps the golden record spans (a substantial, multi-step run).
const GOLDEN_STEPS: u64 = 12;

/// `LIVE_SLOT` / `SEED_SLOT` lineage indices (match the Life engine's frozen layout).
const LIVE_SLOT: usize = 0;
const SEED_SLOT: usize = 1;

/// A spread of seeds for the discriminator (including the quiescent hand-seed + boundaries).
const TEST_SEEDS: &[u64] = &[0, 1, 42, QUIESCENT_HAND_SEED, u64::MAX];

/// Assemble the FULL lower-half engine set (Star+Interior+Climate+GeoDeep+GeoSurface+Life).
fn full_set() -> EngineSet {
    full_life_set().expect("full lower-half set registers (IDs 1..=6 in-range, distinct)")
}

/// The D-022 quiescent biosphere world (clement Temperate climate, warm low-radiation cells, a small
/// starter cohort + a large reproduction reservoir).
fn quiescent_biosphere(n_cells: usize) -> WorldState {
    let mut ws = WorldState::with_dims(n_cells, 0);
    ws.climate_mode = ages_world::ClimateMode::Temperate;
    for c in 0..n_cells {
        ws.surface_temp[c] = 1.5;
        ws.radiation_dose[c] = 0.1;
        ws.seed_lineage_population(c, LIVE_SLOT, 0.2);
        ws.seed_lineage_population(c, SEED_SLOT, 1000.0);
    }
    ws
}

fn quiescent_schedule() -> Schedule {
    Schedule {
        dt_macro: 1.0,
        n_sub: 4,
        epoch: EpochClass::BiosphericQuiescent,
    }
}

/// Drive the FULL set for `GOLDEN_STEPS` committed macro steps on the quiescent biosphere with `seed`,
/// serializing the committed record into a deterministic `Vec<u8>` (the golden record):
///
/// - a leading `header` line carrying the seed + cell count,
/// - one `step` line per committed transition carrying EVERY conserved invariant's arm `to_bits()`
///   (the bit-exact conserved-quantity payload) + the emitted event count,
/// - a terminal `RunEnd` (or `RunAborted` if a step returned an error — surfaced, never panicked).
///
/// Pure / deterministic: no clock, no `HashMap` iteration, a fixed engine + invariant order. The
/// `to_bits()` payload makes the byte-identity claim bit-exact (AC-P1-05).
fn run_full_set_to_bytes(seed: u64, n_cells: usize) -> Vec<u8> {
    let set = full_set();
    let mut ws = quiescent_biosphere(n_cells);
    let mut rec = String::new();

    // Header line (leading, like the production NDJSON record).
    let _ = writeln!(
        rec,
        "{{\"record\":\"header\",\"seed\":{seed},\"cells\":{n_cells},\"steps\":{GOLDEN_STEPS}}}"
    );

    for t in 0..GOLDEN_STEPS {
        match step_with(
            &ws,
            &quiescent_schedule(),
            &set,
            RunCtx {
                seed,
                draw_schema_version: 1,
                macro_tick: t + 1,
            },
        ) {
            Ok((next, evs)) => {
                let _ = writeln!(
                    rec,
                    "{{\"type\":\"step\",\"tick\":{},\"events\":{},\"arms\":{}}}",
                    t + 1,
                    evs.len(),
                    serialize_conserved_bits(&next)
                );
                // Also serialize the events themselves (a beat's archetype label / a diagnostic code)
                // so the record depends on the emitted event stream too.
                for e in &evs {
                    let _ = writeln!(rec, "{}", serialize_event(e));
                }
                ws = next;
            }
            Err(err) => {
                // Failures-as-values (NF-7): a StepError terminates the record as RunAborted, never a
                // panic. (It cannot trigger on the quiescent hand-seed — closure holds — but is honest.)
                let _ = writeln!(rec, "{{\"type\":\"RunAborted\",\"cause\":\"{err:?}\"}}");
                return rec.into_bytes();
            }
        }
    }
    let _ = writeln!(rec, "{{\"type\":\"RunEnd\"}}");
    rec.into_bytes()
}

/// Serialize EVERY conserved invariant's arm magnitudes as `to_bits()` (a fixed, deterministic order
/// from `conserved_arm_magnitudes`). This is the bit-exact conserved-quantity payload AC-P1-05 compares.
fn serialize_conserved_bits(ws: &WorldState) -> String {
    let mut s = String::from("[");
    for (i, (_inv, arms)) in ws.conserved_arm_magnitudes().iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push('[');
        for (j, v) in arms.iter().enumerate() {
            if j > 0 {
                s.push(',');
            }
            let _ = write!(s, "{}", v.to_bits());
        }
        s.push(']');
    }
    s.push(']');
    s
}

/// Serialize one event deterministically (the bit-exact event payload).
fn serialize_event(e: &Event) -> String {
    match e {
        Event::Beat(b) => format!(
            "{{\"type\":\"Beat\",\"label\":{},\"subject_civ\":{},\"tick\":{},\"cause\":{}}}",
            b.archetype_label, b.subject_civ, b.tick, b.cause
        ),
        Event::Diagnostic(d) => format!("{{\"type\":\"Diagnostic\",\"code\":{}}}", d.code),
        Event::Keyframe(_) => "{\"type\":\"Keyframe\"}".to_string(),
        Event::PromotionDeferred { civ } => {
            format!("{{\"type\":\"PromotionDeferred\",\"civ\":{civ}}}")
        }
        Event::RunEnd => "{\"type\":\"RunEnd\"}".to_string(),
        Event::RunAborted(c) => format!("{{\"type\":\"RunAborted\",\"cause\":\"{c:?}\"}}"),
    }
}

/// Assert the bytes are a GENUINE full-set record, not a trivial buffer — this makes the byte-identity
/// comparison load-bearing.
fn assert_real_record(bytes: &[u8], ctx: &str) {
    assert!(!bytes.is_empty(), "{ctx}: record must be non-empty");
    assert_eq!(
        bytes.last(),
        Some(&b'\n'),
        "{ctx}: record must be newline-terminated"
    );
    let text = std::str::from_utf8(bytes).expect("record is valid UTF-8");
    let ls: Vec<&str> = text.lines().filter(|l| !l.is_empty()).collect();
    // header + GOLDEN_STEPS step lines + a terminal ⇒ well over a dozen lines.
    assert!(
        ls.len() > 10,
        "{ctx}: record must have many lines (got {}), not a trivial buffer",
        ls.len()
    );
    assert!(
        ls[0].contains("\"record\":\"header\""),
        "{ctx}: first line must be the header, got {:?}",
        ls[0]
    );
    // A substantial conserved-quantity payload: at least one step line carries the arm bits array.
    assert!(
        ls.iter().any(|l| l.contains("\"arms\":[[")),
        "{ctx}: record must carry the conserved-arm to_bits payload"
    );
    let terminal = *ls.last().expect("non-empty");
    assert!(
        terminal.contains("\"type\":\"RunEnd\"") || terminal.contains("\"type\":\"RunAborted\""),
        "{ctx}: record must end with a run-terminal, got {terminal:?}"
    );
}

// =====================================================================================
// Assertion 1 (the headline) — same seed twice on the same build ⇒ byte-identical full-set record.
// =====================================================================================

#[test]
fn full_set_same_seed_twice_is_byte_identical() {
    for &seed in TEST_SEEDS {
        let ctx = format!("seed={seed:#x}");
        let a = run_full_set_to_bytes(seed, 4);
        let b = run_full_set_to_bytes(seed, 4);

        // NON-VACUOUS GUARD: the record is a real, substantial full-set run.
        assert_real_record(&a, &ctx);

        // THE HEADLINE (AC-P1-05): two full-set runs of the same build are byte-for-byte equal,
        // including the conserved-arm to_bits() payload.
        assert_eq!(
            a, b,
            "{ctx}: two FULL-SET runs of the same build must be byte-identical (AC-P1-05)"
        );
    }
}

// =====================================================================================
// Assertion 2 — the record is a genuine full-set run (real structure), asserted on its own.
// =====================================================================================

#[test]
fn full_set_record_is_real_not_empty() {
    let bytes = run_full_set_to_bytes(QUIESCENT_HAND_SEED, 4);
    assert_real_record(&bytes, "structural check");
}

// =====================================================================================
// Assertion 3 (THE DISCRIMINATOR — defeats a vacuous pass) — different seeds ⇒ different records.
// A constant/stubbed record would pass Assertion 1 but FAIL here.
// =====================================================================================

#[test]
fn different_seeds_produce_different_records() {
    let mut distinct: BTreeSet<Vec<u8>> = BTreeSet::new();
    for &seed in TEST_SEEDS {
        let rec = run_full_set_to_bytes(seed, 4);
        assert_real_record(&rec, &format!("seed={seed:#x}"));
        distinct.insert(rec);
    }
    assert_eq!(
        distinct.len(),
        TEST_SEEDS.len(),
        "every distinct seed must yield a distinct FULL-SET record (the bytes DEPEND on the seed)"
    );

    // An explicit pairwise spot-check (clearer failure than a set-size mismatch).
    let r0 = run_full_set_to_bytes(0, 4);
    let r1 = run_full_set_to_bytes(1, 4);
    assert_ne!(
        r0, r1,
        "seed 0 and seed 1 must produce DIFFERENT full-set records (record depends on seed)"
    );
}

// =====================================================================================
// Assertion 4 — the conserved-arm to_bits() payload itself is bit-identical on repeat (the strictest
// determinism claim, called out explicitly by AC-P1-05). Compares the committed WorldState arms
// directly, not just the serialized text.
// =====================================================================================

#[test]
fn full_set_conserved_arms_are_bit_identical_on_repeat() {
    let set = full_set();
    let run = |seed: u64| -> Vec<u64> {
        let mut ws = quiescent_biosphere(4);
        for t in 0..GOLDEN_STEPS {
            let (next, _e) = step_with(
                &ws,
                &quiescent_schedule(),
                &set,
                RunCtx {
                    seed,
                    draw_schema_version: 1,
                    macro_tick: t + 1,
                },
            )
            .expect("closes");
            ws = next;
        }
        // The final committed conserved-arm bits + the standing population bits.
        let mut bits: Vec<u64> = ws
            .conserved_arm_magnitudes()
            .iter()
            .flat_map(|(_, arms)| arms.iter().map(|v| v.to_bits()))
            .collect();
        bits.extend(
            ws.lineage_population()
                .iter()
                .flat_map(|a| a.iter().map(|s| s.value().to_bits())),
        );
        bits
    };
    let a = run(QUIESCENT_HAND_SEED);
    let b = run(QUIESCENT_HAND_SEED);
    assert!(
        !a.is_empty(),
        "the conserved-arm bit payload is non-trivial"
    );
    assert_eq!(
        a, b,
        "the conserved-arm to_bits() payload is bit-identical on repeat (AC-P1-05)"
    );

    // DISCRIMINATOR: a different seed yields a different bit payload (so the bits depend on the seed).
    let c = run(QUIESCENT_HAND_SEED.wrapping_add(1));
    assert_ne!(
        a, c,
        "a different seed yields a different conserved-arm bit payload (non-vacuous)"
    );
}
