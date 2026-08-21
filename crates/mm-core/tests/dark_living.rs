//! Does dropping the chloroplast ever pay?
//!
//! `docs/ECONOMY.md` §1 measured `gross` income at a flat **2,400 across all fourteen shipped
//! genomes**, because every one of them builds a chloroplast — so each "strategy" in `genomes/`
//! is the ancestor plus a bill, and `docs/ZOO.md` §2.5 concludes that the fitness gradient over
//! loadouts therefore points at shedding organelles and never at adding one.
//!
//! `genomes/ghoul.mm` is the exception the library never shipped: `scavenger.mm` with the
//! chloroplast build removed and nothing else touched. In the light it is crushed — 8 cells
//! against 1,228 in a 20,000-tick arena match, which is the control working. The question is
//! whether there is anywhere it wins, and §5.3 says where to look: `the_vent.ron` and
//! `the_black_smoker.ron` are the only two worlds where the autotroph finishes at zero, because
//! past the disc light is **absent** rather than contested.
//!
//! If the ghoul beats the scavenger there, then carrying a chloroplast is a real cost that a real
//! world can charge for, and the library has its first genome that is not an autotroph with a
//! side-job. If it does not, "a chloroplast is strictly dominant" is stronger than free light
//! alone explains, which is a more interesting result than the one this probe expects.
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test dark_living -- --ignored --nocapture
//! ```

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
fn where_a_chloroplast_is_dead_weight() {
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(60_000);

    eprintln!("\nghoul (no chloroplast) against scavenger, {ticks} ticks\n");
    eprintln!("{:<26} {:>7} {:>8} {:>10} {:>9}", "world", "cells", "ghoul", "scavenger", "verdict");
    for name in [
        "scenarios/the_vent.ron",
        "scenarios/the_black_smoker.ron",
        "scenarios/the_scattering.ron",
        "scenarios/soup.ron",
    ] {
        let text = std::fs::read_to_string(root(name)).expect("scenario");
        let scenario = Scenario::from_ron(&text).expect("parse");
        let mut world = World::new(scenario).expect("world");
        let cohorts = world.place_community(
            &[("ghoul", &asm("genomes/ghoul.mm"), 16), ("scav", &asm("genomes/scavenger.mm"), 16)],
            Placement::Spread,
        );
        world.run(ticks);
        let census = world.census(&cohorts);
        let g = census.cohort("ghoul").map_or(0, |c| c.cells);
        let s = census.cohort("scav").map_or(0, |c| c.cells);
        eprintln!(
            "{:<26} {:>7} {:>8} {:>10} {:>9}",
            name.trim_start_matches("scenarios/").trim_end_matches(".ron"),
            census.total,
            g,
            s,
            if g > s * 2 {
                "ghoul"
            } else if s > g * 2 {
                "scavenger"
            } else {
                "level"
            },
        );
    }
    eprintln!("\n  the soup row is the control: in full light the chloroplast must win outright");
}
