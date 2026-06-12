//! M76-CIV-GUARANTEE tuning sweep — run the civ_rich chain at a chosen `genesis_resource_charge`
//! and report, PER SEED: peak tool_count (AC-CIV-03), classified end-outcome (AC-CIV-01/02), life
//! onset, and the CARBON_ARM_BIOMASS trace (genesis / min / max / at-first-civ) that the Technology
//! resource gate reads. Lets the orchestrator sweep the endowment magnitude against the joint target:
//! tool_count > 0 on EVERY seed AND Dead=0 (life preserved, habitable).
//!
//! Usage: `cargo run --release -p ages-harness-census --example civ_tuning_sweep -- <charge> [corpus]`
#![allow(clippy::doc_markdown, clippy::cast_possible_truncation)]

use ages_constants::ConstantsTable;
use ages_harness_census::{census_constants, civ_tuning_detail, CivTuningDetail};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let charge: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.5);
    let corpus: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(8);

    // D-121: parallelize ACROSS seeds (each seed sim is a pure deterministic fn of (seed, constants)), with
    // the INNER per-cell science forced SERIAL (AGES_SCIENCE_THREADS=1) so N seeds × hw does not
    // oversubscribe. Byte-identical (per-seed pure; serial science = a valid partition). ~core-count×
    // faster for the corpus. SAFETY: set the env BEFORE any sim runs (threads inherit the process env).
    std::env::set_var("AGES_SCIENCE_THREADS", "1");

    let mut table = ConstantsTable::civ_rich();
    table.emergence.genesis_resource_charge = charge;
    let floor = table.emergence.tech_resource_floor;

    // Compute every seed's detail IN PARALLEL (one thread per seed; the OS schedules ~core-count at a
    // time). Collect into an index-ordered Vec so the printed output is deterministic regardless of
    // completion order.
    let seeds: Vec<u64> = (0..corpus).map(census_constants::nth_seed).collect();
    let mut details: Vec<CivTuningDetail> = Vec::with_capacity(seeds.len());
    std::thread::scope(|scope| {
        let table = &table;
        let handles: Vec<_> = seeds
            .iter()
            .map(|&seed| scope.spawn(move || civ_tuning_detail(seed, table)))
            .collect();
        for h in handles {
            details.push(h.join().expect("seed sim thread"));
        }
    });

    println!("=== civ_rich tuning sweep @ genesis_resource_charge={charge} (corpus={corpus}, tech_resource_floor={floor}) ===");
    println!("  per seed: tools=peak per-civ tool_count | union=distinct tools EVER discovered (ceiling ~30) | forms/bands realized | civ | conf | life | end | biomass[gen/min/max/@civ]");
    // Decode a capability bit: bit = (form_id*3 + band)*2 + channel  (DEPTH_BANDS=3, CHANNEL_BUCKETS=2).
    let decode = |union: u64| -> (u32, [bool; 8], [bool; 3]) {
        let mut forms = [false; 8];
        let mut bands = [false; 3];
        for bit in 0..64u32 {
            if union & (1u64 << bit) != 0 {
                let shape = (bit / 2) as usize;
                let band = shape % 3;
                let form_id = shape / 3;
                if form_id < 8 {
                    forms[form_id] = true;
                }
                if band < 3 {
                    bands[band] = true;
                }
            }
        }
        (union.count_ones(), forms, bands)
    };

    let mut tools_zero = 0u32;
    let mut dead_or_nonhab = 0u32;
    let mut life_count = 0u32;
    let mut civ_bearing = 0u32;
    for (i, d) in details.iter().enumerate() {
        let seed = seeds[i];
        if d.max_tool_count == 0 {
            tools_zero += 1;
        }
        if d.life_onset {
            life_count += 1;
        }
        if d.n_civ > 0 {
            civ_bearing += 1;
        }
        let outcome = format!("{:?}", d.end_outcome);
        let habitable = matches!(outcome.as_str(), "Microbial");
        if !habitable {
            dead_or_nonhab += 1;
        }
        let (union, forms, bands) = decode(d.cap_union);
        let nforms = forms.iter().filter(|&&b| b).count();
        let bandstr: String = (0..3)
            .map(|b| {
                if bands[b] {
                    (b'0' + b as u8) as char
                } else {
                    '-'
                }
            })
            .collect();
        println!(
            "  seed={seed:#018x} tools={:<3} union={:<3} forms={}/5 bands={} gdepth={:<2} g2@{:?} bio>floor@{:?} civ={:<3} conf={:<3} life={:<5} end={:<10} biomass[{:.3}/{:.3}/{:.3}/{:.3}]",
            d.max_tool_count,
            union,
            nforms,
            bandstr,
            d.end_max_graph_depth,
            d.first_tick_gdepth2,
            d.last_tick_biomass_above_floor,
            d.n_civ,
            d.max_confirmed,
            d.life_onset,
            outcome,
            d.biomass_genesis,
            d.biomass_min,
            d.biomass_max,
            d.biomass_at_first_civ,
        );
    }
    println!("--- SUMMARY @ charge={charge} ---");
    println!("  seeds with tool_count==0 : {tools_zero}/{corpus}  (AC-CIV-03 needs 0)");
    println!("  seeds non-Microbial end  : {dead_or_nonhab}/{corpus}  (AC-CIV-01/02 needs 0)");
    println!("  life-onset seeds         : {life_count}/{corpus}");
    println!("  civ-bearing seeds        : {civ_bearing}/{corpus}");
}
