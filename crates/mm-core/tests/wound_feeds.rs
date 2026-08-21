//! Does a wound that feeds the wounder rescue a spiker?
//!
//! `EcologyConfig::spike_draw` is `docs/ZOO.md` §1's missing half — that table lists a wound
//! feeding the wounder as ranked "first of everything" by `docs/FEEDING.md` §8 and never done, and
//! what shipped instead was `bleed_rate`, which puts a victim's cytoplasm *in the water*. This
//! measures the fix against the three genomes that carry a spike.
//!
//! **`stalker.mm` is the wrong genome to judge it by**, which `tests/stalker_gain.rs` found the
//! hard way: it deals 11,507 wounds in 30,000 ticks across twelve cells — 0.38 a tick, from cells
//! each touching about six neighbours — because its badge check keeps the weapon retracted unless
//! the nearest thing is not kin. `docs/ECONOMY.md` §1's table says the same thing in one number:
//! its `spike` column is **0** where `hunter.mm`'s is 640. A draw cannot feed a cell that is not
//! stabbing.
//!
//! So the three are run together and the reading that matters is the *difference between the
//! arms*, genome by genome:
//!
//! * `hunter.mm` holds its spike out permanently and has no stomach — the pure test of whether a
//!   wound is worth anything on its own.
//! * `sentinel.mm` holds it out at full extension and has a lysosome, so it can also scavenge
//!   what it kills. If the draw works anywhere it should work here.
//! * `stalker.mm` is the control that should barely move, for the reason above.
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test wound_feeds -- --ignored --nocapture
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

fn count(world: &World, cohorts: &[Cohort], label: &str) -> u32 {
    world.census(cohorts).cohort(label).map_or(0, |c| c.cells)
}

#[test]
#[ignore = "a probe; run it on purpose"]
fn what_a_feeding_wound_is_worth() {
    let settle: u64 = std::env::var("MM_SETTLE").ok().and_then(|s| s.parse().ok()).unwrap_or(4_000);
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(30_000);

    eprintln!("\nspiker introduced into settled ancestors at t={settle}, then {ticks} ticks\n");
    eprintln!(
        "{:<16} {:>8} {:>8} {:>7} {:>10} {:>9} {:>9}",
        "genome", "draw", "prey", "spiker", "wounds", "drawn", "scavenged"
    );
    for genome in ["genomes/hunter.mm", "genomes/sentinel.mm", "genomes/stalker.mm"] {
        for draw in [0, Q10_ONE / 4, Q10_ONE, Q10_ONE * 4] {
            let mut scenario = Scenario::from_ron(
                &std::fs::read_to_string(root("scenarios/predator_introduction.ron"))
                    .expect("scenario"),
            )
            .expect("parse");
            scenario.biology.ecology.spike_draw = draw;
            let mut world = World::new(scenario).expect("world");
            let mut cohorts = world
                .place_community(&[("prey", &asm("genomes/ancestor.mm"), 24)], Placement::Spread);
            world.run(settle);
            let mut later = world.place_community(&[("spike", &asm(genome), 12)], Placement::Spread);
            cohorts.append(&mut later);

            let (mut wounds, mut drawn, mut scavenged) = (0u64, 0i64, 0i64);
            for _ in 0..ticks {
                world.run(1);
                let r = world.report();
                wounds += u64::from(r.ecology.wounded);
                drawn += r.ecology.drawn;
                scavenged += r.ecology.scavenged;
            }
            eprintln!(
                "{:<16} {:>8} {:>8} {:>7} {:>10} {:>9} {:>9}",
                genome.trim_start_matches("genomes/").trim_end_matches(".mm"),
                if draw == 0 { "off".to_string() } else { format!("{}/1024", draw) },
                count(&world, &cohorts, "prey"),
                count(&world, &cohorts, "spike"),
                wounds,
                drawn / i64::from(Q10_ONE),
                scavenged / i64::from(Q10_ONE),
            );
        }
    }
}
