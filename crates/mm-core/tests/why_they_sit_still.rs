//! Twelve predators, full tanks, over their divide weight — and not one birth in 40,000 ticks.
//!
//! `tests/why_the_tank_pays.rs` traced both arms of the mass-scaled reserve and found a shape
//! nobody asked for. With the tank flat the engulfer reproduces from the moment it lands: 13
//! cells at t=25,000, 68 by t=50,000, 678 by t=110,000. With the tank scaled by mass it sits at
//! **exactly twelve — the founder count — for forty thousand ticks**, every one of them at an
//! identical energy and an identical mass 183, with no cell under age 2,000 anywhere in the
//! lineage. Then between t=60,000 and t=70,000 it goes 15 to 374, and ends at 1,337 against the
//! flat arm's 678.
//!
//! Nothing about that dormancy is explained by the obvious gates. They hold 5,685 units against a
//! `division_energy` of 20 — two hundred and eighty times over — and mass 183 against
//! `engulfer.mm`'s own `IMM 140`. The `too poor` column is zero in every sample of both arms.
//!
//! So this asks the question directly rather than reasoning about it, using the same per-cell
//! read `tests/invasion_probe.rs` used to settle what stops a predator dividing on a packed
//! slide. `try_split` has three gates and they are pure functions of state a caller can read:
//! energy against `division_energy`, mass against twice `division_matter`, pressure against
//! `split_pressure`. If every predator reads **clear** on all three, then whatever is stopping
//! them is upstream of `try_split` — the genome not reaching `SPLIT`, or `BUD` failing to raise a
//! daughter buffer — and that is a different investigation with a different instrument.
//!
//! # What it found, and the fix it produced
//!
//! `wedged` in essentially every sample of both arms, `poor` and `small` never. The dormant
//! predators were not short of anything — they were too big to divide, and division was the only
//! way a cell in this engine ever got smaller. `MetabolicRates::catabolism_rate` is the way out,
//! and the last two arms here are the measurement of it.
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test why_they_sit_still -- --ignored --nocapture
//! ```

use mm_core::census::root_of;
use mm_core::fixed::{q10, Q10_ONE};
use mm_core::{Placement, Scenario, World};

fn root(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

fn asm(genome: &str) -> Vec<u8> {
    let source = std::fs::read_to_string(root(genome)).expect("genome");
    mm_asm::assemble(&source).expect("assemble").bytes
}

#[test]
#[ignore = "a probe; run it on purpose"]
fn which_gate_holds_them() {
    let settle: u64 =
        std::env::var("MM_SETTLE").ok().and_then(|s| s.parse().ok()).unwrap_or(20_000);
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(40_000);

    // Catabolism off in the first two arms so the trap is reproduced exactly as it was found,
    // and on in the second two so the fix is measured against it rather than asserted.
    for (label, per_mass, catabolism) in [
        ("flat, no catabolism", 0, 0),
        ("tank x mass, none", q10(20), 0),
        ("flat, catabolism", 0, q10(1) / 4),
        ("tank x mass, catabolism", q10(20), q10(1) / 4),
    ] {
        let text = std::fs::read_to_string(root("scenarios/predator_introduction.ron"))
            .expect("scenario");
        let mut scenario = Scenario::from_ron(&text).expect("parse");
        scenario.biology.metabolism.rates.reserve_per_mass = per_mass;
        scenario.biology.metabolism.rates.catabolism_rate = catabolism;
        let (div_energy, div_matter, gate) = (
            scenario.biology.division_energy,
            scenario.biology.division_matter.saturating_mul(2),
            scenario.biology.split_pressure,
        );
        let mut world = World::new(scenario).expect("world");

        let mut cohorts = world
            .place_community(&[("prey", &asm("genomes/ancestor.mm"), 24)], Placement::Spread);
        world.run(settle);
        let mut later = world
            .place_community(&[("pred", &asm("genomes/engulfer.mm"), 12)], Placement::Spread);
        cohorts.append(&mut later);
        let want = cohorts.iter().find(|c| c.label == "pred").map_or(u32::MAX, |c| c.root);

        eprintln!("\n=== {label} ===");
        eprintln!(
            "{:>7} {:>6} {:>7} {:>7} {:>7} {:>7} {:>8} {:>10} {:>10}",
            "tick", "pred", "poor", "small", "wedged", "clear", "press p50", "split try",
            "split fail"
        );
        // Slide-wide refusal counters, accumulated. They mix prey and predator, so what they are
        // read for is the *difference* between the arms and the share with no reason attached —
        // `failed_splits` minus the three is a `SPLIT` that found no daughter buffer at all,
        // which is the signature of a genome that never got as far as copying itself.
        let (mut tried, mut failed, mut reasons) = (0u64, 0u64, 0u64);
        for step in 1..=8 {
            for _ in 0..(ticks / 8) {
                world.run(1);
                let r = world.report();
                tried += u64::from(r.biology.births) + u64::from(r.biology.failed_splits);
                failed += u64::from(r.biology.failed_splits);
                reasons += u64::from(r.biology.split_no_energy)
                    + u64::from(r.biology.split_no_mass)
                    + u64::from(r.biology.split_wedged);
            }
            let pressure = world.pressure();
            let (mut poor, mut small, mut wedged, mut clear) = (0, 0, 0, 0);
            let mut press: Vec<i32> = Vec::new();
            let mut n = 0;
            for i in world.cells().iter() {
                if root_of(world.archive(), world.cells().species[i]) != want {
                    continue;
                }
                n += 1;
                let squeezed = pressure.get(i).copied().unwrap_or(0);
                press.push(squeezed);
                if world.cells().energy[i] < div_energy {
                    poor += 1;
                } else if world.cells().mass[i] < div_matter {
                    small += 1;
                } else if gate > 0 && squeezed > gate {
                    wedged += 1;
                } else {
                    clear += 1;
                }
            }
            press.sort_unstable();
            eprintln!(
                "{:>7} {:>6} {:>7} {:>7} {:>7} {:>7} {:>8} {:>10} {:>10}",
                settle + step * (ticks / 8),
                n,
                poor,
                small,
                wedged,
                clear,
                if press.is_empty() { 0 } else { press[press.len() / 2] },
                tried,
                failed,
            );
        }
        eprintln!(
            "  gates: energy >= {}, mass >= {}, pressure <= {}. \
             Slide-wide: {failed} refusals, {reasons} with a reason, \
             {} with none (no daughter buffer).",
            div_energy / Q10_ONE,
            div_matter / Q10_ONE,
            gate,
            failed.saturating_sub(reasons),
        );
    }
}
