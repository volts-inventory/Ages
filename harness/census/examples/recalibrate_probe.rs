//! M75-RECALIBRATE probe — run the AC-P5 census at a chosen constants profile and dump every
//! AC-P5-01 band + AC-P5-02 floor + AC-P5-03 reachability gate, plus per-civ flourish detail
//! (`n_civ`, `tool_count`, civ lifespan) on the civ-bearing seeds.
//!
//! Usage: `cargo run -p ages-harness-census --example recalibrate_probe -- <provisional|civ_rich> [corpus]`
//!
//! This is the EMPIRICAL measurement tool for the graduation: it reports the realized bands so the
//! BASELINE (current default) and GRADUATED (flourish levers on at default) can be compared on the
//! REAL census (L106), not isolated probes.

use ages_constants::ConstantsTable;
use ages_harness_census::{
    run_corpus_with_constants, run_one_with_constants, CensusGate, OutcomeClass,
};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let profile = args.get(1).map_or("provisional", String::as_str);
    let corpus: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(64);
    // Optional lever overrides for calibration sweeps: arg 3 = chemosynthesis_strength, arg 4 =
    // solvent_menu_spread. Absent ⇒ the profile's own values.
    let chemo_override: Option<f64> = args.get(3).and_then(|s| s.parse().ok());
    let solvent_override: Option<f64> = args.get(4).and_then(|s| s.parse().ok());

    let mut table = match profile {
        "civ_rich" => ConstantsTable::civ_rich(),
        _ => ConstantsTable::provisional(),
    };
    if let Some(v) = chemo_override {
        table.emergence.chemosynthesis_strength = v;
    }
    if let Some(v) = solvent_override {
        table.emergence.solvent_menu_spread = v;
    }

    println!(
        "=== AC-P5 census @ {profile} (corpus={corpus}) chemo={} solvent={} ===",
        table.emergence.chemosynthesis_strength, table.emergence.solvent_menu_spread
    );
    let census = run_corpus_with_constants(corpus, &table);

    // Honest post-thermostat AC-P5-01 bands (see ledger census_class_band_constraints).
    let bands = [
        ("Dead", OutcomeClass::Dead, 0.30, 0.15),
        ("Frozen", OutcomeClass::Frozen, 0.28, 0.15),
        ("Boiled", OutcomeClass::Boiled, 0.25, 0.15),
        ("Microbial", OutcomeClass::Microbial, 0.18, 0.10),
    ];
    println!("-- AC-P5-01 four-class bands (center+-half_width, margin = hw - |x-c|) --");
    for (name, class, center, hw) in bands {
        let x = census.class_fraction(class);
        let margin = hw - (x - center).abs();
        let status = if margin > 0.0 { "IN " } else { "OUT" };
        println!("  {name:<10} = {x:.4}  band {center}+-{hw}  margin={margin:+.4} [{status}]");
    }

    println!("-- AC-P5-02 rarity floors --");
    let floors = [
        (CensusGate::Intelligence, 1.0 / 512.0),
        (CensusGate::Snowball, 1.0 / 64.0),
        (CensusGate::TectonicMobile, 1.0 / 64.0),
        (CensusGate::TectonicStagnant, 1.0 / 64.0),
        (CensusGate::TectonicEpisodic, 1.0 / 64.0),
    ];
    for (gate, floor) in floors {
        let f = census.gate_fraction(gate);
        let status = if f >= floor { "OK " } else { "LOW" };
        println!("  {gate:<22?} = {f:.4}  floor={floor:.5} [{status}]");
    }

    println!("-- AC-P5-03 reachability --");
    for gate in [CensusGate::LifeOnset, CensusGate::MindDiffuse] {
        println!("  {gate:<22?} = {:.4}", census.gate_fraction(gate));
    }

    // Per-civ flourish detail: walk the corpus seeds, find civ-bearing runs, report tool_count +
    // civ lifespan at the FINAL keyframe (the deliverable demo — does a rare civ flourish?).
    println!("-- civ-flourish detail (per seed: n_civ, max tool_count, civ lifespan ticks) --");
    let mut civ_bearing = 0u32;
    for i in 0..corpus {
        let seed = ages_harness_census::census_constants::nth_seed(i);
        let detail = ages_harness_census::civ_flourish_detail(seed, &table);
        if detail.n_civ > 0 {
            civ_bearing += 1;
            println!(
                "  seed={seed:#018x} n_civ={} max_tool_count={} max_lifespan={} max_confirmed={}",
                detail.n_civ, detail.max_tool_count, detail.max_lifespan, detail.max_confirmed
            );
        }
    }
    println!("civ-bearing seeds: {civ_bearing}/{corpus}");
    let _ = run_one_with_constants; // keep import if detail path changes
}
