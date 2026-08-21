//! What catabolism does to a slide that has no predator on it.
//!
//! [`MetabolicRates::catabolism_rate`] ships on, and it earned that: it takes an introduced
//! engulfer from 93 cells to 543 by t=60,000 and removes the forty-thousand-tick dormancy that
//! `tests/why_they_sit_still.rs` traced to a cell being too big to divide with no way back down.
//!
//! But it changes what a *wedged* cell does, and on a settled slide nearly every cell is wedged —
//! `pressure` sits three to five times over the division gate for the whole population, not just
//! for predators. So it is not a predator feature with a predator's blast radius, and the first
//! thing it broke was `m5_phylogeny::the_archive_does_not_grow_with_time`, whose proxy for
//! archive size is the whole snapshot and is therefore dominated by how many cells are in it.
//!
//! This measures the side effect on its own terms, with nothing hunting anything: does letting
//! wedged cells shrink raise the cell count, and does it cost body size to do it?
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test catabolism_cost -- --ignored --nocapture
//! ```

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
fn what_it_costs_a_quiet_slide() {
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(30_000);

    eprintln!("\nsoup, ancestor only, {ticks} ticks\n");
    eprintln!(
        "{:>12} {:>7} {:>9} {:>9} {:>6} {:>8} {:>8} {:>8}",
        "catabolism", "cells", "mass p50", "mass p90", "area", "births", "deaths", "mean age"
    );
    for rate in [0, q10(1) / 8, q10(1) / 4, q10(1) / 2, q10(1)] {
        let text = std::fs::read_to_string(root("scenarios/soup.ron")).expect("scenario");
        let mut scenario = Scenario::from_ron(&text).expect("parse");
        scenario.biology.metabolism.rates.catabolism_rate = rate;
        let mut world = World::new(scenario).expect("world");
        world.place_community(&[("auto", &asm("genomes/ancestor.mm"), 24)], Placement::Spread);

        let (mut births, mut deaths) = (0u64, 0u64);
        for _ in 0..ticks {
            world.run(1);
            births += u64::from(world.report().biology.births);
            deaths += u64::from(world.report().biology.deaths);
        }
        let n = world.cells().len();
        let mut mass: Vec<i32> =
            world.cells().iter().map(|i| world.cells().mass[i] / Q10_ONE).collect();
        mass.sort_unstable();
        let mut area = 0f64;
        for i in world.cells().iter() {
            let r = f64::from(mm_core::biology::radius(world.cells(), i)) / f64::from(Q10_ONE);
            area += std::f64::consts::PI * r * r;
        }
        let slide = f64::from(world.scenario().width) * f64::from(world.scenario().height);
        let ages: u64 = world.cells().iter().map(|i| u64::from(world.cells().age[i])).sum();
        eprintln!(
            "{:>12} {:>7} {:>9} {:>9} {:>5}% {:>8} {:>8} {:>8}",
            rate,
            n,
            mass[(mass.len() - 1) / 2],
            mass[(mass.len() - 1) * 9 / 10],
            ((area / slide) * 100.0) as u32,
            births,
            deaths,
            if n == 0 { 0 } else { ages / n as u64 },
        );
    }
    eprintln!("\n  `growth_rate` for comparison is q10(1); the shipped catabolism is a quarter of it");
}
