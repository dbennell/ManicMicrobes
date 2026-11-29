//! What would make an armed body affordable, and what that costs everywhere else.
//!
//! Three mechanisms have now failed to make a spiker viable, and each ruled out the explanation
//! before it: a steering gain (`tests/stalker_gain.rs`), a wound that feeds the wounder
//! (`tests/wound_feeds.rs`), and internal digestion before either (`docs/ZOO.md` §6.2). The books
//! say why, and they have said it all along:
//!
//! ```text
//!   genome      gross  upkeep  spike    net
//!   ancestor     1200     250      0    950
//!   scavenger    1200     309      0    891
//!   sentinel     1200     497      0    703
//!   stalker      1200     617      5    578
//!   hunter       1200     376    640    184
//! ```
//!
//! **Carrying a spike is not the expensive part. Extending it is.** The hunter's organelle bill is
//! 126 above the ancestor's; what ruins it is 640 a tick — 53% of its entire gross — to hold the
//! weapon out before it has touched anything. `EcologyConfig::spike_upkeep` is that charge, and
//! the spike's own catalogue entry names itself the dial: *"This is the main dial on whether the
//! food web has a second level."*
//!
//! # What this must not do
//!
//! `docs/ZOO.md` §8 is the standard and it cuts both ways: *"A hunter that loses in a bright still
//! pond and wins in the dark is the result. A hunter that wins everywhere is a bug of the same
//! kind as a hunter that loses everywhere — both mean the world has one answer."* The catalogue
//! agrees in its own words: *"if violence is cheaper than metabolism then every lineage grows one,
//! eats everything and starves."*
//!
//! So this sweeps the price across several worlds at once, and the reading that matters is not
//! "does the armed lineage survive" but **whether the ranking still differs by world**. A price
//! that lifts it everywhere is as wrong as the one that sinks it everywhere.
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test armed_price -- --ignored --nocapture
//! ```

use mm_core::census::Cohort;
use mm_core::fixed::Q10_ONE;
use mm_core::{Placement, Scenario, World};

fn root(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

fn asm(genome: &str) -> Vec<u8> {
    let source = std::fs::read_to_string(root(genome)).expect("genome");
    mm_asm::assemble(&source).expect("assemble").bytes
}

fn share(world: &World, cohorts: &[Cohort], label: &str) -> u32 {
    let census = world.census(cohorts);
    census.cohort(label).map_or(0, |c| c.share(census.total))
}

#[test]
#[ignore = "a probe; run it on purpose"]
fn what_price_makes_a_spiker_viable() {
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(30_000);

    // The worlds, chosen to disagree. The soup is the bright still control the armed lineage
    // should keep losing; `photosynthesis_or_die` is the lean water where another cell's body is
    // the best carbon on offer; `the_vent` is a small lit disc with a crowded rim.
    let worlds = [
        "scenarios/soup.ron",
        "scenarios/the_scattering.ron",
    ];
    // (label, divisor on the extension charge, divisor on the spike organelle's own upkeep)
    // Now sweeping the far sense rather than the price: `blocks` is how many blocks of
    // `mm_core::glow`'s lattice a photosensor gathers, and zero is the world every genome
    // before ISA 16 lived in. The price is left exactly as shipped, because §10.12 measured
    // that moving it breaks the guardrail.
    let prices: [(&str, i32, i32); 3] =
        [("far sense off", 0, 1), ("far 4 blocks", 4, 1), ("far 8 blocks", 8, 1)];

    eprintln!("\nsentinel and hunter against the ancestor, {ticks} ticks, seeded together\n");
    eprintln!(
        "{:<20} {:<24} {:>7} {:>8} {:>9} {:>8}",
        "price", "world", "cells", "auto", "sentinel", "stalker"
    );
    for (label, hold, carry) in prices {
        for world_path in worlds {
            let text = std::fs::read_to_string(root(world_path)).expect("scenario");
            let mut scenario = Scenario::from_ron(&text).expect("parse");
            scenario.biology.ecology.far_sight.blocks = hold;
            // Through `set_specs`, because the catalogue keeps its table private — a scenario
            // reprices by handing back a whole table, which is also how a `.ron` does it.
            let _ = carry;

            let mut world = World::new(scenario).expect("world");
            let cohorts = world.place_community(
                &[
                    ("auto", &asm("genomes/ancestor.mm"), 16),
                    ("sent", &asm("genomes/sentinel.mm"), 8),
                    ("hunt", &asm("genomes/stalker.mm"), 8),
                ],
                Placement::Spread,
            );
            world.run(ticks);
            let census = world.census(&cohorts);
            eprintln!(
                "{:<20} {:<24} {:>7} {:>7}‰ {:>8}‰ {:>7}‰",
                label,
                world_path.trim_start_matches("scenarios/").trim_end_matches(".ron"),
                census.total,
                share(&world, &cohorts, "auto"),
                share(&world, &cohorts, "sent"),
                share(&world, &cohorts, "hunt"),
            );
        }
        eprintln!();
    }
    let _ = Q10_ONE;
    eprintln!("  a price is only right if the ranking still differs by world — see docs/ZOO.md §8");
}
