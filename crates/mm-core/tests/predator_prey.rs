//! Is there a predator–prey curve anywhere in the library, and what does it look like?
//!
//! M8's second acceptance test asks for "a stable predator–prey oscillation" and has never had a
//! world to ask it in. `tests/regime_matrix.rs` found one by accident:
//! `photosynthesis_or_die.ron` under `rival_light` gives `engulfer.mm` 744 permille and 1,212
//! meals in 10,000 ticks, against 3 permille and 126 meals on the soup. Both of `docs/FEEDING.md`
//! §4's conditions are met there and nowhere else — light is contested, so an autotroph's income
//! is capped, *and* the water holds almost no dissolved matter, so another cell's body is the
//! only structural carbon on offer.
//!
//! A share at one moment cannot tell a boom from a steady state, so this traces the two cohorts
//! over time. Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test predator_prey -- --ignored --nocapture
//! MM_WORLD=scenarios/soup.ron cargo test --release -p mm-core --test predator_prey -- \
//!     --ignored --nocapture
//! ```

use mm_core::ruleset::RulesetLibrary;
use mm_core::{Placement, World};

fn root(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

fn asm(genome: &str) -> Vec<u8> {
    let source = std::fs::read_to_string(root(genome)).expect("genome");
    mm_asm::assemble(&source).expect("assemble").bytes
}

fn library() -> RulesetLibrary {
    let mut lib = RulesetLibrary::new();
    for entry in std::fs::read_dir(root("rulesets")).expect("rulesets/") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "ron") {
            let stem = path.file_stem().expect("stem").to_string_lossy().to_string();
            let text = std::fs::read_to_string(&path).expect("ruleset");
            lib.insert(&stem, &text).expect("parse ruleset");
        }
    }
    lib
}

#[test]
#[ignore = "a probe; run it on purpose"]
fn trace_the_two_cohorts() {
    let world_path = std::env::var("MM_WORLD")
        .unwrap_or_else(|_| "scenarios/photosynthesis_or_die.ron".into());
    let arm = std::env::var("MM_ARM").unwrap_or_else(|_| "rival_light".into());
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(60_000);
    let every: u64 = std::env::var("MM_EVERY").ok().and_then(|s| s.parse().ok()).unwrap_or(2_000);

    let lib = library();
    let text = std::fs::read_to_string(root(&world_path)).expect("scenario");
    let scenario = lib
        .load_scenario_as(&text, if arm.is_empty() { None } else { Some(&arm) })
        .expect("scenario");
    let mut world = World::new(scenario).expect("world");

    let prey = asm("genomes/ancestor.mm");
    let pred = asm("genomes/engulfer.mm");
    let cohorts = world.place_community(
        &[("prey", prey.as_slice(), 24), ("pred", pred.as_slice(), 8)],
        Placement::Spread,
    );

    eprintln!("{world_path} [{arm}], {ticks} ticks\n");
    eprintln!(
        "{:>8} {:>7} {:>7} {:>7} {:>8} {:>8} {:>9} {:>8}",
        "tick", "cells", "prey", "pred", "births", "deaths", "swallowed", "carrion"
    );
    let (mut births, mut deaths, mut swallowed) = (0u64, 0u64, 0u64);
    for step in 0..(ticks / every) {
        for _ in 0..every {
            world.run(1);
            let r = world.report();
            births += u64::from(r.biology.births);
            deaths += u64::from(r.biology.deaths);
            swallowed += u64::from(r.ecology.engulfed);
        }
        let census = world.census(&cohorts);
        let n = |k: &str| census.cohort(k).map_or(0, |c| c.cells);
        eprintln!(
            "{:>8} {:>7} {:>7} {:>7} {:>8} {:>8} {:>9} {:>8}",
            (step + 1) * every,
            census.total,
            n("prey"),
            n("pred"),
            births,
            deaths,
            swallowed,
            world.report().biology.to_carrion,
        );
        // Reported as a running total rather than reset per window, because the interesting
        // question is whether eating ever *stops* — a predator that ate early and starved and a
        // predator still eating look identical in a per-window count that has gone to zero.
    }
}
