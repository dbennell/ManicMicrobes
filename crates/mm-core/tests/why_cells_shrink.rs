//! Why a slide with less carbon on it holds *more, smaller* cells instead of fewer normal ones.
//!
//! `tests/lean_slide.rs` found that thinning the soup's structural carbon 32-fold unjams the
//! slide — `pressure` p50 falls from 4,096 to 215, under the 1,024 division gate, and the share
//! of the population free to divide goes from 4 permille to 865. What it also found, and did not
//! explain, is that the population does not thin out with the carbon. It goes the other way:
//! 1,122 cells at mean mass ~54 become 2,005 at a fraction of it, and on
//! `predator_introduction.ron` 3,297 ancestors become 5,938 at mass p50 17.
//!
//! That matters because it is what stops a lean slide being the answer on its own. A predator
//! whose whole strategy is being twice its prey's bulk cannot work in a world where the prey
//! have shrunk to mass 12 — `tests/invasion_probe.rs` watched `engulfer.mm` stall at mass 5-8,
//! blocked by its own `IMM 140` rather than by the crowd, in exactly the world that had finally
//! made room for it.
//!
//! # The proposed mechanism, and it is a genome property rather than an engine one
//!
//! **`ancestor.mm`'s `#divide` gene has no mass gate.** It reads membrane slot 0, reading 1 —
//! energy — compares it against 100, and splits. It never asks how big it is. The only floor
//! under it is the engine's own `division_matter * 2`, which is eight whole units.
//!
//! So in a rich world a cell grows until `growth_pressure` stops it, sits wedged at mass ~60,
//! and cannot divide. In a lean world nothing is wedged, so it divides the moment it can afford
//! the copy — and `SPLIT` halves its mass. Equilibrium mass is then whatever a cell can regain
//! between two divisions, which in lean water is very little. **The population converts scarce
//! carbon into many small cells because nothing in the genome asks it not to.**
//!
//! `engulfer.mm` is the control that makes this checkable: it *does* gate on mass, `IMM 140`
//! before the energy test, and it is the genome that stalls rather than proliferates when the
//! carbon goes away.
//!
//! This probe tests that by building the missing gate into the ancestor at several thresholds
//! and running them on the same lean water. If the mechanism is right, a gated lineage should
//! hold **fewer and heavier** cells than an ungated one on identical carbon.
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test why_cells_shrink -- --ignored --nocapture
//! ```

use mm_core::fixed::Q10_ONE;
use mm_core::scenario::Seeding;
use mm_core::{Placement, Scenario, World};

fn root(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

/// `ancestor.mm` with a mass gate in front of its energy gate, at `big` whole units.
///
/// The inserted block is `engulfer.mm`'s idiom verbatim — reading 0 of membrane slot 0 is the
/// cell's own mass in whole units — so this is the shipped ancestor plus the one test its
/// `#divide` gene does not make, and nothing else. `big` of zero returns it unchanged, which is
/// the control.
fn gated_ancestor(big: u8) -> Vec<u8> {
    let source = std::fs::read_to_string(root("genomes/ancestor.mm")).expect("genome");
    if big == 0 {
        return mm_asm::assemble(&source).expect("assemble").bytes;
    }
    let stock = "        GENE    #divide\n        ONE\n";
    let gated = format!(
        "        GENE    #divide\n\
         \x20       ZERO\n\
         \x20       ZERO\n\
         \x20       OGET\n\
         \x20       IMM     {big}\n\
         \x20       CMP\n\
         \x20       ONE\n\
         \x20       ADD\n\
         \x20       JMPZ    lean\n\
         \x20       ONE\n"
    );
    assert!(source.contains(stock), "ancestor.mm's divide gene has moved");
    let patched = source.replace(stock, &gated);
    mm_asm::assemble(&patched).expect("assemble").bytes
}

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
fn a_mass_gate_is_what_decides_cell_size() {
    let settle: u64 = std::env::var("MM_SETTLE").ok().and_then(|s| s.parse().ok()).unwrap_or(8_000);
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(10_000);
    let carbon: i64 = std::env::var("MM_CARBON").ok().and_then(|s| s.parse().ok()).unwrap_or(32);

    eprintln!(
        "\nsoup with structural carbon at 1/{carbon} of shipped; \
         {settle} settling then {ticks} ticks\n"
    );
    eprintln!(
        "{:>10} {:>7} {:>6} {:>9} {:>9} {:>8} {:>8} {:>8} {:>8}",
        "mass gate", "cells", "area", "mass p50", "mass p90", "press", "clear‰", "births", "deaths"
    );
    for big in [0u8, 24, 48, 96, 160] {
        let text = std::fs::read_to_string(root("scenarios/soup.ron")).expect("scenario");
        let mut scenario = Scenario::from_ron(&text).expect("parse");
        let structural = scenario.biology.structural_chemical;
        for s in &mut scenario.seeding {
            if let Seeding::Uniform { chemical, per_square } = s {
                if *chemical == structural {
                    *per_square = (i64::from(*per_square) / carbon) as i32;
                }
            }
        }
        let gate = scenario.biology.split_pressure;
        let mut world = World::new(scenario).expect("world");
        world.place_community(&[("auto", &gated_ancestor(big), 24)], Placement::Spread);
        world.run(settle);

        let (mut births, mut deaths) = (0u64, 0u64);
        for _ in 0..ticks {
            world.run(1);
            births += u64::from(world.report().biology.births);
            deaths += u64::from(world.report().biology.deaths);
        }

        let n = world.cells().len();
        if n == 0 {
            eprintln!("{:>10} {:>7} — extinct", big, 0);
            continue;
        }
        let mut mass: Vec<i32> =
            world.cells().iter().map(|i| world.cells().mass[i] / Q10_ONE).collect();
        mass.sort_unstable();
        let pressure = world.pressure();
        let mut press: Vec<i32> = world.cells().iter().map(|i| pressure.get(i).copied().unwrap_or(0)).collect();
        press.sort_unstable();
        let clear = press.iter().filter(|p| **p <= gate).count();

        eprintln!(
            "{:>10} {:>7} {:>5}% {:>9} {:>9} {:>8} {:>7}‰ {:>8} {:>8}",
            if big == 0 { "none".to_string() } else { big.to_string() },
            n,
            area_percent(&world),
            mass[(mass.len() - 1) / 2],
            mass[(mass.len() - 1) * 9 / 10],
            press[press.len() / 2],
            clear * 1000 / n,
            births,
            deaths,
        );
    }
}
