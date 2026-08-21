//! Fix-4 probe (rarity filter): is the closed-form "climate latches dead" doom verdict SOUND against
//! the SIMULATED outcome? The `viable_config` filter (crates/seedbank) refuses a seed up front when its
//! baseline `world_lum` falls outside the climate-viable band `[LO, HI]`, calling it provably Frozen /
//! Boiled. That is a test of latch ACTIVATION, not SUFFICIENCY. This probe runs the ACTUAL kernel over a
//! seed range and cross-tabulates the closed-form verdict against the committed `OutcomeClass`, so we can
//! see whether out-of-band seeds really do freeze / boil (a sound filter) or whether the filter over-culls
//! toward temperate worlds (deleting reachable snowball / runaway worlds from the UI).
//!
//! `#[ignore]`d: it drives ~200 full 64-cell / 192-step runs (~minutes). Run on demand:
//!   cargo test -p ages-harness-census --test climate_verdict_soundness -- --ignored --nocapture

use ages_constants::ConstantsTable;
use ages_engines::{climate_lum_viable, world_luminosity_factor};
use ages_harness_census::{run_one_with_constants, OutcomeClass};

/// The closed-form baseline luminosity for a seed under a table (mirrors `seedbank::viability::world_lum`
/// without a dev-dep on the seedbank crate — same underlying engine call).
fn world_lum(seed: u64, c: &ConstantsTable) -> f64 {
    world_luminosity_factor(seed, c.draw_schema_version, c.emergence.luminosity_spread)
}

#[test]
#[ignore = "drives ~200 full census runs (~minutes) — on-demand measurement, run with --ignored --nocapture"]
fn climate_dead_verdict_matches_the_simulated_outcome() {
    const N: u64 = 200;
    let c = ConstantsTable::provisional();

    // Confusion cells: [closed-form doomed?][simulated Frozen/Boiled?]
    let mut doomed_and_extreme = 0u32; // filter says dead, sim freezes/boils  (SOUND cull)
    let mut doomed_not_extreme = 0u32; // filter says dead, sim does NOT        (OVER-cull)
    let mut viable_and_extreme = 0u32; // filter passes, sim freezes/boils      (MISSED / leaked)
    let mut viable_not_extreme = 0u32; // filter passes, sim does not           (correct pass)
    let mut cls = [0u32; 4]; // Dead, Frozen, Boiled, Microbial

    for seed in 0..N {
        let wl = world_lum(seed, &c);
        let closed_doomed = !climate_lum_viable(wl);
        let outcome = run_one_with_constants(seed, &c).outcome;
        let extreme = matches!(outcome, OutcomeClass::Frozen | OutcomeClass::Boiled);
        match outcome {
            OutcomeClass::Dead => cls[0] += 1,
            OutcomeClass::Frozen => cls[1] += 1,
            OutcomeClass::Boiled => cls[2] += 1,
            OutcomeClass::Microbial => cls[3] += 1,
        }
        match (closed_doomed, extreme) {
            (true, true) => doomed_and_extreme += 1,
            (true, false) => doomed_not_extreme += 1,
            (false, true) => viable_and_extreme += 1,
            (false, false) => viable_not_extreme += 1,
        }
    }

    let doomed = doomed_and_extreme + doomed_not_extreme;
    let over_cull_rate = if doomed > 0 {
        f64::from(doomed_not_extreme) / f64::from(doomed)
    } else {
        0.0
    };
    println!("\n=== climate doom-verdict soundness over {N} seeds (fixes 1+2 applied) ===");
    println!("simulated classes: Dead {} Frozen {} Boiled {} Microbial {}", cls[0], cls[1], cls[2], cls[3]);
    println!("closed-form DOOMED (world_lum out of band): {doomed}/{N}");
    println!("  of those, actually Frozen/Boiled (sound cull): {doomed_and_extreme}");
    println!("  of those, NOT extreme (OVER-cull):             {doomed_not_extreme}  => over-cull rate {over_cull_rate:.3}");
    println!("closed-form VIABLE (in band): {}/{N}", viable_and_extreme + viable_not_extreme);
    println!("  yet Frozen/Boiled anyway (leaked extreme):     {viable_and_extreme}");
    println!("  not extreme (correct pass):                    {viable_not_extreme}");
    println!("========================================================================\n");

    // No hard assertion yet — this is the measurement that DECIDES the verdict change + its threshold.
    // (After recalibration this becomes a bound: over_cull_rate must be small.)
    assert!(doomed + viable_and_extreme + viable_not_extreme == N as u32);
}
