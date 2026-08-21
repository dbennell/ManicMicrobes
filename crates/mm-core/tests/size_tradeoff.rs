//! Why everything in the library carries a chloroplast, and what it would take not to.
//!
//! `docs/ECONOMY.md` §1 measured that `gross` income is a flat **2,400** across all fourteen
//! shipped genomes and read it as a pricing problem — "no reprice of `OrganelleCatalogue` can fix
//! it, because no entry in the catalogue except the mitochondrion appears in the income
//! expression at all". True, and it is the smaller half. The larger half is that **neither side
//! of the books scales with the cell**:
//!
//! * income is `throughput_per_param * param * throttle * light`, with no size term at all, so a
//!   param-60 chloroplast fixes the same amount in a mass-20 cell as in a mass-206 one;
//! * upkeep "depends only on the loadout — its types, its `param`s and ... its control words"
//!   (`Capacities::upkeep`'s own note), so mass is free to hold.
//!
//! In life the two scale and they scale *differently*: light income with intercepted surface,
//! maintenance with biomass, so income per unit mass falls as `1/r`. That divergence is why
//! photoautotrophy stops paying above a size, why no large fast motile organism lives on light,
//! and why getting big forces a switch to eating — ingestion scales with gut, light does not.
//! Here there is no such size, so a chloroplast is free money at every scale.
//!
//! Two rates now exist for it, both defaulted off: [`MetabolicRates::mass_upkeep`] charges for
//! holding mass, and [`MetabolicRates::light_per_perimeter`] bounds fixation by the cell's own
//! boundary. **Neither works alone and the pairing is the point.** The bound alone makes income
//! go as `sqrt(mass)` and penalises *small* cells if anything; the charge alone makes everything
//! shrink with no reason to specialise. Together, income goes as `sqrt(mass)` against a cost
//! going as `mass`, and past some size the only way to pay the bill is to eat someone who has
//! already concentrated the energy.
//!
//! The reading that matters is not the population. It is **what fraction of each lineage still
//! carries a chloroplast**, because that is the question `docs/ZOO.md` has been asking since it
//! was written and no dial has ever moved.
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test size_tradeoff -- --ignored --nocapture
//! ```

use mm_core::census::{root_of, Cohort};
use mm_core::fixed::Q10_ONE;
use mm_core::{Placement, Scenario, World};

fn root(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

fn asm(genome: &str) -> Vec<u8> {
    let source = std::fs::read_to_string(root(genome)).expect("genome");
    mm_asm::assemble(&source).expect("assemble").bytes
}

/// (cells, mass p50, permille carrying a chloroplast) for one lineage.
fn lineage(world: &World, cohorts: &[Cohort], label: &str) -> (u32, i32, u32) {
    let census = world.census(cohorts);
    let Some(r) = census.cohort(label) else { return (0, 0, 0) };
    if r.cells == 0 {
        return (0, 0, 0);
    }
    let want = r.root;
    let mut mass: Vec<i32> = Vec::new();
    let mut lit = 0u32;
    for i in world.cells().iter() {
        if root_of(world.archive(), world.cells().species[i]) != want {
            continue;
        }
        mass.push(world.cells().mass[i] / Q10_ONE);
        if world.cells().slots(i).iter().any(|o| {
            o.is_present() && o.kind == mm_core::OrganelleType::Chloroplast
        }) {
            lit += 1;
        }
    }
    mass.sort_unstable();
    (r.cells, mass[(mass.len() - 1) / 2], lit * 1000 / r.cells)
}

#[test]
#[ignore = "a probe; run it on purpose"]
fn does_size_ever_stop_paying() {
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(40_000);
    let world_path =
        std::env::var("MM_WORLD").unwrap_or_else(|_| "scenarios/soup.ron".to_string());

    // `light_per_perimeter` 512 is calibrated: a mass-60 cell's perimeter admits about 3,900
    // `Q10`, which is what a param-60 chloroplast asks for — so the ordinary ancestor is right at
    // the bound and anything smaller is under it. `mass_upkeep` 8 costs a mass-60 cell about 480
    // `Q10` a tick against the ancestor's whole loadout bill of 460, so it roughly doubles the
    // cost of being an ordinary cell and quadruples it for a predator at mass 200.
    let arms: [(i32, i32); 7] = [
        (0, 0),
        (0, 512),
        (2, 0),
        (8, 0),
        (2, 512),
        (8, 512),
        (16, 512),
    ];

    eprintln!("\n{world_path}, {ticks} ticks, ancestor + engulfer + scavenger seeded\n");
    eprintln!(
        "{:>6} {:>7} {:>7}  {:>22}  {:>22}  {:>22} {:>7}",
        "mass", "perim", "cells", "auto  n/mass/chloro", "engulf  n/mass/chloro",
        "scav  n/mass/chloro", "meals"
    );
    for (mass_upkeep, per_perimeter) in arms {
        let text = std::fs::read_to_string(root(&world_path)).expect("scenario");
        let mut scenario = Scenario::from_ron(&text).expect("parse");
        scenario.biology.metabolism.rates.mass_upkeep = mass_upkeep;
        scenario.biology.metabolism.rates.light_per_perimeter = per_perimeter;
        let mut world = World::new(scenario).expect("world");

        let (a, e, s) =
            (asm("genomes/ancestor.mm"), asm("genomes/engulfer.mm"), asm("genomes/scavenger.mm"));
        let cohorts = world.place_community(
            &[("auto", &a, 24), ("engulf", &e, 8), ("scav", &s, 8)],
            Placement::Spread,
        );

        let mut meals = 0u64;
        for _ in 0..ticks {
            world.run(1);
            meals += u64::from(world.report().ecology.engulfed);
        }

        let fmt = |(n, m, c): (u32, i32, u32)| format!("{n:>6} {m:>5} {c:>5}‰");
        eprintln!(
            "{:>6} {:>7} {:>7}  {:>22}  {:>22}  {:>22} {:>7}",
            mass_upkeep,
            per_perimeter,
            world.cells().len(),
            fmt(lineage(&world, &cohorts, "auto")),
            fmt(lineage(&world, &cohorts, "engulf")),
            fmt(lineage(&world, &cohorts, "scav")),
            meals,
        );
    }
    eprintln!("\n  chloro‰ is the share of that lineage still carrying a chloroplast.");
    eprintln!("  1000‰ everywhere means the trade-off did not arrive, whatever else moved.");
}
