//! Does a phosphorus ceiling hold a slide open, or only delay its closing?
//!
//! `scenarios/the_open_water.ron` is built on `tests/phosphorus_governor.rs`'s reading: sixty-four
//! `Q10` a square takes the soup from 1,146 cells at 102% area to 491 at 45%, with `pressure`
//! falling from four times the division gate to the gate itself and the share of cells free to
//! divide going from nothing to 364 permille — all with the light untouched. Sparse *and* lit,
//! which is the combination nothing else in the library has.
//!
//! **That reading was taken 12,000 ticks after settling, and this probe exists because that may
//! not be long enough.** The same too-short window has now produced three wrong conclusions in
//! this project: `docs/ZOO.md` §10.4's engulfer, §10.6's carbon, and §10.9's outcrops, which held
//! their shape for 20,000 ticks and were gone by 60,000 because **cells carry phosphate off the
//! deposits and a corpse drops it where it falls**. A nucleus's phosphate is not consumed, it is
//! *borrowed* — returned to the square when the cell dies — so a phosphorus ceiling is a ceiling
//! on the standing crop only while the standing crop is not yet recycling it.
//!
//! So this runs long and reports the shape rather than the endpoint: area, pressure and the share
//! of cells clear to divide, at intervals, against the shipped level as the control.
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test open_water -- --ignored --nocapture
//! ```

use mm_core::fixed::Q10_ONE;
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

fn area_percent(world: &World) -> u32 {
    let mut area = 0f64;
    for i in world.cells().iter() {
        let r = f64::from(mm_core::biology::radius(world.cells(), i)) / f64::from(Q10_ONE);
        area += std::f64::consts::PI * r * r;
    }
    let slide = f64::from(world.scenario().width) * f64::from(world.scenario().height);
    ((area / slide) * 100.0) as u32
}

#[test]
#[ignore = "a probe; run it on purpose"]
fn does_the_room_last() {
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(120_000);
    let every: u64 = std::env::var("MM_EVERY").ok().and_then(|s| s.parse().ok()).unwrap_or(20_000);

    for level in [4096i32, 64, 32, 16] {
        let text = std::fs::read_to_string(root("scenarios/the_open_water.ron")).expect("scenario");
        let mut scenario = Scenario::from_ron(&text).expect("parse");
        for s in &mut scenario.seeding {
            if let Seeding::Uniform { chemical, per_square } = s {
                if *chemical == PHOSPHORUS {
                    *per_square = level;
                }
            }
        }
        let gate = scenario.biology.split_pressure;
        let mut world = World::new(scenario).expect("world");
        let cohorts = world.place_community(
            &[
                ("auto", &asm("genomes/ancestor.mm"), 20),
                ("scav", &asm("genomes/scavenger.mm"), 8),
                ("sent", &asm("genomes/sentinel.mm"), 8),
            ],
            Placement::Spread,
        );
        let start_p = world.substrate().total_chem()[PHOSPHORUS];

        eprintln!("\n=== phosphorus {level} a square ===");
        eprintln!(
            "{:>8} {:>7} {:>6} {:>8} {:>7} {:>9} {:>8} {:>6} {:>6} {:>6}",
            "tick", "cells", "area", "press", "clear‰", "P in water", "nucleated", "auto", "scav",
            "sent"
        );
        for step in 1..=(ticks / every) {
            world.run(every);
            let n = world.cells().len();
            if n == 0 {
                eprintln!("{:>8}   extinct", step * every);
                break;
            }
            let pressure = world.pressure();
            // `.get`, not `[]`. `World::pressure` is scratch from the collision pass and can be
            // shorter than the arena — a cell born since it was filled has no entry — so direct
            // indexing panics on exactly the slides this probe exists to run.
            let mut press: Vec<i32> =
                world.cells().iter().map(|i| pressure.get(i).copied().unwrap_or(0)).collect();
            press.sort_unstable();
            let clear = press.iter().filter(|p| **p <= gate).count();
            let nucleated = world
                .cells()
                .iter()
                .filter(|i| {
                    world.cells().slots(*i).iter().any(|o| {
                        o.is_present() && o.kind == mm_core::OrganelleType::Nucleus
                    })
                })
                .count();
            let left = world.substrate().total_chem()[PHOSPHORUS];
            let census = world.census(&cohorts);
            let share = |k: &str| census.cohort(k).map_or(0, |c| c.share(census.total));
            eprintln!(
                "{:>8} {:>7} {:>5}% {:>8} {:>6}‰ {:>8}‰ {:>9} {:>5}‰ {:>5}‰ {:>5}‰",
                step * every,
                n,
                area_percent(&world),
                press[press.len() / 2],
                clear * 1000 / n,
                if start_p == 0 { 0 } else { left * 1000 / start_p },
                nucleated,
                share("auto"),
                share("scav"),
                share("sent"),
            );
        }
    }
}
