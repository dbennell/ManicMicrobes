//! Does a bigger tank pay for a cell that eats rarely?
//!
//! `tests/storage_binds.rs` found the reading this is built on: an engulfer introduced into a
//! settled slide sits at **1,012–1,014 permille of `energy_reserve` in every sample**, pinned at
//! the leak threshold and destroying its surplus every tick, while the prey sit at 48–51. The
//! tank is the predator's binding store and nobody else's, which makes
//! [`MetabolicRates::reserve_per_mass`] the first lever all day whose benefit is *asymmetric* by
//! construction — worth nothing to something that earns a little every tick, worth everything to
//! something that earns a lot, rarely.
//!
//! The caveat that shapes this probe: on a settled slide the predator is energy-**saturated**
//! rather than hungry, and `tests/invasion_probe.rs` says what actually holds it back is space.
//! So a bigger tank cannot help there, and testing it there would prove nothing. It can only pay
//! where meals are genuinely sporadic.
//!
//! # Making meals sporadic without stacking the deck
//!
//! Everything that thins a slide in this engine also hurts the predator — that is the day's
//! recurring rule, and phosphorus is no exception, since a predator needs a nucleus like anything
//! else and is the rarer lineage when nuclei are rationed. So sparsity is **not** the variable
//! here. Each world is run twice, with the tank flat and with it scaled, and the comparison is
//! always within a world: whatever a sparse slide costs the predator, it costs it equally in both
//! arms and cancels.
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test sporadic_meals -- --ignored --nocapture
//! ```

use mm_core::census::{root_of, Cohort};
use mm_core::fixed::{q10, Q10_ONE};
use mm_core::scenario::Seeding;
use mm_core::{Placement, Scenario, World};

fn root(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

fn asm(genome: &str) -> Vec<u8> {
    let source = std::fs::read_to_string(root(genome)).expect("genome");
    mm_asm::assemble(&source).expect("assemble").bytes
}

const PHOSPHORUS: usize = 6;

/// (cells, mass p50, energy as permille of that cell's own reserve, p50)
fn read(world: &World, cohorts: &[Cohort], label: &str) -> (u32, i32, i32) {
    let census = world.census(cohorts);
    let Some(r) = census.cohort(label) else { return (0, 0, 0) };
    if r.cells == 0 {
        return (0, 0, 0);
    }
    let want = r.root;
    let rates = &world.scenario().biology.metabolism.rates;
    let (mut mass, mut full) = (Vec::new(), Vec::new());
    for i in world.cells().iter() {
        if root_of(world.archive(), world.cells().species[i]) != want {
            continue;
        }
        mass.push(world.cells().mass[i] / Q10_ONE);
        // Against this cell's *own* reserve, not the flat rate — otherwise the scaled arm would
        // read as fuller simply because the denominator moved.
        let reserve = mm_core::metabolism::reserve_for(rates, world.cells().mass[i]).max(1);
        full.push(((world.cells().energy[i] as i64 * 1000) / reserve as i64) as i32);
    }
    mass.sort_unstable();
    full.sort_unstable();
    (r.cells, mass[(mass.len() - 1) / 2], full[(full.len() - 1) / 2])
}

#[test]
#[ignore = "a probe; run it on purpose"]
fn does_a_bigger_tank_pay_a_rare_eater() {
    let settle: u64 =
        std::env::var("MM_SETTLE").ok().and_then(|s| s.parse().ok()).unwrap_or(20_000);
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(60_000);

    // (label, phosphorus per square or 0 to leave the world alone, reserve_per_mass)
    let arms: [(&str, i32, i32); 6] = [
        ("packed, flat tank", 0, 0),
        ("packed, tank x mass", 0, q10(20)),
        ("sparse P=64, flat", 64, 0),
        ("sparse P=64, x mass", 64, q10(20)),
        ("sparse P=64, x mass x4", 64, q10(80)),
        ("packed, tank x mass x4", 0, q10(80)),
    ];

    eprintln!("\npredator_introduction, engulfer introduced at t={settle}, then {ticks} ticks\n");
    eprintln!(
        "{:<24} {:>7} {:>8} {:>9} {:>7} {:>8} {:>9} {:>8}",
        "arm", "prey", "prey p50", "prey full", "pred", "pred p50", "pred full", "meals"
    );
    for (label, phosphorus, reserve_per_mass) in arms {
        let text = std::fs::read_to_string(root("scenarios/predator_introduction.ron"))
            .expect("scenario");
        let mut scenario = Scenario::from_ron(&text).expect("parse");
        scenario.biology.metabolism.rates.reserve_per_mass = reserve_per_mass;
        if phosphorus > 0 {
            for s in &mut scenario.seeding {
                if let Seeding::Uniform { chemical, per_square } = s {
                    if *chemical == PHOSPHORUS {
                        *per_square = phosphorus;
                    }
                }
            }
        }
        let mut world = World::new(scenario).expect("world");

        let mut cohorts = world
            .place_community(&[("prey", &asm("genomes/ancestor.mm"), 24)], Placement::Spread);
        world.run(settle);
        let mut later = world
            .place_community(&[("pred", &asm("genomes/engulfer.mm"), 12)], Placement::Spread);
        cohorts.append(&mut later);

        let mut meals = 0u64;
        for _ in 0..ticks {
            world.run(1);
            meals += u64::from(world.report().ecology.engulfed);
        }

        let (pn, pm, pf) = read(&world, &cohorts, "prey");
        let (dn, dm, df) = read(&world, &cohorts, "pred");
        eprintln!(
            "{:<24} {:>7} {:>8} {:>8}‰ {:>7} {:>8} {:>8}‰ {:>8}",
            label, pn, pm, pf, dn, dm, df, meals
        );
    }
    eprintln!(
        "\n  'full' is energy as a share of that cell's *own* reserve, so the scaled arms are\n  \
         measured against their own larger tank rather than flattered by a moved denominator.\n  \
         A predator still pinned at ~1000‰ has filled whatever tank it was given."
    );
}
