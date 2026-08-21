//! Is the slide bounded by matter or by room, and what changes when it is bounded by matter?
//!
//! Measured on the soup at carrying capacity: the cells hold **3.6% of the slide's structural
//! carbon** and the other 96.4% is still dissolved. `soup.ron` seeds chemical 4 at 409,600 a
//! square, ~1.68e9 over the slide, and 1,125 cells at mean mass 54,823 `Q10` account for 6.2e7
//! of it. **The slide runs out of room roughly twenty-five times before it runs out of
//! building material.**
//!
//! That single fact chains through every symptom the ecology has:
//!
//! * area-bound means every cell is wedged — `pressure` 3,856–5,188 `Q10` against a
//!   `split_pressure` of 1,024 (`tests/invasion_probe.rs`);
//! * wedged means nothing divides — 190 refusals per birth (`tests/turnover_probe.rs`);
//! * nothing dividing means no succession, and no vacancy for an invader, which is why a
//!   predator dropped into a mature slide eats 125 cells and leaves 3 descendants
//!   (`tests/introduction_probe.rs`).
//!
//! `docs/ZOO.md` §6.5 already noticed the exception without generalising it: `the_lean_water` is
//! "the one world in the library whose limit is not area", and it is the one world where
//! `sleeper.mm`'s dormancy gene wins, *because* a unit of upkeep saved there turns into another
//! cell instead of having nowhere to go.
//!
//! So this sweeps the one number — how much structural carbon the water holds — and reports
//! whether the slide is a sediment or a population at each setting. It changes nothing in the
//! engine: seeding is a scenario's own field.
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test lean_slide -- --ignored --nocapture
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

/// The cells' combined area as a share of the slide, in percent. Above 100% they are inside
/// each other and no solver can fix it.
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
fn matter_bound_or_area_bound() {
    let settle: u64 = std::env::var("MM_SETTLE").ok().and_then(|s| s.parse().ok()).unwrap_or(8_000);
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(60_000);

    eprintln!("\nsoup, structural carbon swept; {settle} settling then {ticks} ticks\n");
    eprintln!(
        "{:>8} {:>7} {:>6} {:>9} {:>8} {:>8} {:>8} {:>10} {:>8} {:>8}",
        "carbon", "cells", "area", "in bodies", "press", "clear‰", "births", "deaths", "refused",
        "mean age"
    );
    // Divisors on `soup.ron`'s own 409,600 a square. 1 is the shipped slide.
    for divisor in [1i64, 2, 4, 8, 16, 32, 64] {
        let text = std::fs::read_to_string(root("scenarios/soup.ron")).expect("scenario");
        let mut scenario = Scenario::from_ron(&text).expect("parse");
        let structural = scenario.biology.structural_chemical;
        // Only the structural chemical. Thinning everything would confound "no bricks" with
        // "no fuel", and the question here is specifically about bricks.
        for s in &mut scenario.seeding {
            if let Seeding::Uniform { chemical, per_square } = s {
                if *chemical == structural {
                    *per_square = (i64::from(*per_square) / divisor) as i32;
                }
            }
        }
        let seeded = scenario
            .seeding
            .iter()
            .find_map(|s| match s {
                Seeding::Uniform { chemical, per_square } if *chemical == structural => {
                    Some(*per_square)
                }
                _ => None,
            })
            .unwrap_or(0);
        let gate = scenario.biology.split_pressure;

        let mut world = World::new(scenario).expect("world");
        world.place_community(&[("auto", &asm("genomes/ancestor.mm"), 24)], Placement::Spread);
        world.run(settle);

        // **Sampled, and long.** The first version of this probe ran 15,000 ticks and read the
        // last one, which cannot tell a carrying capacity from a collapse that has not finished.
        // `scenarios/the_scattering.ron` measured exactly that trap on this exact lever: a
        // carbon-lean slide reached 16,591 cells at t=6,000 and **373 by t=30,000**, because
        // structural carbon is the one input nothing gives back — "leaning on it produces a
        // collapse rather than a cap", with carbon falling 552M to 25M while sugar rose to 11.1
        // billion. A population starving for bricks while sitting on four hundred times its
        // remaining carbon in a form it cannot build with.
        let (mut births, mut deaths, mut refused) = (0u64, 0u64, 0u64);
        let mut trail: Vec<(u64, usize)> = Vec::new();
        for step in 0..ticks {
            world.run(1);
            let r = world.report();
            births += u64::from(r.biology.births);
            deaths += u64::from(r.biology.deaths);
            refused += u64::from(r.biology.failed_splits);
            if (step + 1) % (ticks / 6) == 0 {
                trail.push((settle + step + 1, world.cells().len()));
            }
        }

        let n = world.cells().len();
        let pressure = world.pressure();
        let mut press: Vec<i32> = world.cells().iter().map(|i| pressure.get(i).copied().unwrap_or(0)).collect();
        press.sort_unstable();
        let p50 = if press.is_empty() { 0 } else { press[press.len() / 2] };
        let clear = press.iter().filter(|p| **p <= gate).count();
        let in_bodies: i64 =
            world.cells().iter().map(|i| i64::from(world.cells().mass[i])).sum();
        let dissolved: i64 = i64::from(seeded) * i64::from(world.scenario().width)
            * i64::from(world.scenario().height);
        let ages: u64 = world.cells().iter().map(|i| u64::from(world.cells().age[i])).sum();

        eprintln!(
            "{:>8} {:>7} {:>5}% {:>8}% {:>8} {:>7}‰ {:>8} {:>8} {:>10} {:>8}",
            seeded,
            n,
            area_percent(&world),
            if dissolved + in_bodies == 0 {
                0
            } else {
                in_bodies * 100 / (dissolved + in_bodies)
            },
            p50,
            if n == 0 { 0 } else { clear * 1000 / n },
            births,
            deaths,
            refused,
            if n == 0 { 0 } else { ages / n as u64 },
        );
        let course: Vec<String> = trail.iter().map(|(t, n)| format!("{t}:{n}")).collect();
        eprintln!("      population over time — {}", course.join("  "));
    }
    eprintln!("\n  the gate a cell must read at or under to divide: {} Q10", 1024);
}
