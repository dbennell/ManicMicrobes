//! Does making phosphorus scarce cap the population without shrinking the cells?
//!
//! This is the experiment the rest of the investigation asks for. In order:
//!
//! * the slide fills on **area**, holding 3% of its carbon in bodies, so every cell reads ~4x
//!   the division gate and 190 divisions are refused per birth (`tests/lean_slide.rs`,
//!   `tests/turnover_probe.rs`);
//! * nothing can divide, so nothing turns over and no predator can invade — the gate breakdown
//!   is `wedged` in 100% of samples across four worlds (`tests/invasion_probe.rs`);
//! * thinning **carbon** unjams it and costs body size, because carbon is both the building
//!   material and what sets how big a cell is: at 1/64 the slide breathes and every cell is
//!   mass 12, which is below what a predator can make a living on (`tests/why_cells_shrink.rs`,
//!   `tests/lean_predator.rs`).
//!
//! Phosphorus should not have that failure mode. It is not the bulk of a body — it is 58 units
//! of trace on the **nucleus and nothing else** — and a cell without a nucleus cannot copy its
//! genome, so it cannot divide. So a phosphorus ceiling is a ceiling on the number of cells that
//! can *reproduce*, and it leaves carbon free to say how big each one is. The two knobs come
//! apart, which is what the carbon sweep could not do.
//!
//! It is also already the right kind of resource and the table says so: no source, no decay
//! path, and **zero diffusion and zero advection** — "the only thing that carries phosphate is a
//! cell that ate it". A scarce immobile nutrient makes location matter, which is the one thing
//! `docs/ZOO.md` §2.4 says the library has never had.
//!
//! What is wrong with it today is only the level. Measured on the soup at carrying capacity, the
//! water still holds **995 permille** of its phosphorus (`tests/mineral_limit.rs`): it is seeded
//! about two hundred times above the point where it would bind, on a slide whose hard packing
//! ceiling is an order of magnitude below *that*.
//!
//! The prediction under test: as phosphorus falls, the population falls, **cell mass holds near
//! 60**, area drops below 100%, pressure falls under the division gate, and turnover rises.
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test phosphorus_governor -- --ignored --nocapture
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
fn phosphorus_as_the_ceiling() {
    let settle: u64 = std::env::var("MM_SETTLE").ok().and_then(|s| s.parse().ok()).unwrap_or(8_000);
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(12_000);

    eprintln!("\nsoup, phosphorus swept, carbon left alone; {settle} settling then {ticks} ticks\n");
    eprintln!(
        "{:>8} {:>7} {:>6} {:>9} {:>8} {:>8} {:>8} {:>8} {:>9} {:>7}",
        "P/square", "cells", "area", "mass p50", "press", "clear‰", "births", "deaths", "P left",
        "bare"
    );
    // Absolute levels rather than divisors, because the interesting band turned out to be
    // narrow and entirely inside one factor-of-four step of the first sweep: 81 a square still
    // jams the slide and 20 is a nucleus famine, where 281 cells of 305 carry no nucleus and
    // cannot divide at all. The soup ships 4096.
    let levels: Vec<i32> = std::env::var("MM_LEVELS")
        .ok()
        .map(|v| v.split(',').filter_map(|t| t.trim().parse().ok()).collect())
        .unwrap_or_else(|| vec![81, 64, 56, 48, 40, 32, 24]);
    for level in levels {
        let text = std::fs::read_to_string(root("scenarios/soup.ron")).expect("scenario");
        let mut scenario = Scenario::from_ron(&text).expect("parse");
        for s in &mut scenario.seeding {
            if let Seeding::Uniform { chemical, per_square } = s {
                if *chemical == PHOSPHORUS {
                    *per_square = level;
                }
            }
        }
        let seeded = scenario
            .seeding
            .iter()
            .find_map(|s| match s {
                Seeding::Uniform { chemical, per_square } if *chemical == PHOSPHORUS => {
                    Some(*per_square)
                }
                _ => None,
            })
            .unwrap_or(0);
        let gate = scenario.biology.split_pressure;

        let mut world = World::new(scenario).expect("world");
        world.place_community(&[("auto", &asm("genomes/ancestor.mm"), 24)], Placement::Spread);
        let start = world.substrate().total_chem()[PHOSPHORUS];
        world.run(settle);

        let (mut births, mut deaths) = (0u64, 0u64);
        for _ in 0..ticks {
            world.run(1);
            births += u64::from(world.report().biology.births);
            deaths += u64::from(world.report().biology.deaths);
        }

        let n = world.cells().len();
        if n == 0 {
            eprintln!("{:>8} {:>7}   extinct", seeded, 0);
            continue;
        }
        let mut mass: Vec<i32> =
            world.cells().iter().map(|i| world.cells().mass[i] / Q10_ONE).collect();
        mass.sort_unstable();
        let pressure = world.pressure();
        let mut press: Vec<i32> = world.cells().iter().map(|i| pressure.get(i).copied().unwrap_or(0)).collect();
        press.sort_unstable();
        let clear = press.iter().filter(|p| **p <= gate).count();
        let left = world.substrate().total_chem()[PHOSPHORUS];
        let bare = world
            .cells()
            .iter()
            .filter(|i| {
                !world.cells().slots(*i).iter().any(|o| {
                    o.is_present() && o.kind == mm_core::OrganelleType::Nucleus
                })
            })
            .count();

        eprintln!(
            "{:>8} {:>7} {:>5}% {:>9} {:>8} {:>7}‰ {:>8} {:>8} {:>8}‰ {:>7}",
            seeded,
            n,
            area_percent(&world),
            mass[(mass.len() - 1) / 2],
            press[press.len() / 2],
            clear * 1000 / n,
            births,
            deaths,
            if start == 0 { 0 } else { left * 1000 / start },
            bare,
        );
    }
    eprintln!("\n  the gate a cell must read at or under to divide: 1024 Q10");
    eprintln!("  'bare' is cells with no nucleus — they cannot copy a genome, so they cannot divide");
}
