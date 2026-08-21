//! Can a predator invade a mature slide, if the slide and the predator are built for each other?
//!
//! Everything before this probe is why it exists, so the chain is worth stating once:
//!
//! 1. Every shipped world seeds ~30x more structural carbon than its slide has room for — at
//!    carrying capacity the soup holds **3%** of its own carbon in bodies (`tests/lean_slide.rs`).
//! 2. So the slide is bound by area, and every cell reads `pressure` around 4,000 against a
//!    `split_pressure` of 1,024. 190 divisions are refused per birth.
//! 3. So nothing divides, there are no vacancies, and nothing can invade: `engulfer.mm` dropped
//!    into 3,297 settled ancestors eats **125 cells and leaves 3 descendants**, and the gate
//!    breakdown is `wedged` in 100% of samples across four worlds (`tests/invasion_probe.rs`).
//! 4. Thinning the carbon unjams it — pressure 4,096 -> 215, cells free to divide 4‰ -> 865‰.
//! 5. But it also shrinks the prey, because `ancestor.mm` has **no mass gate**: it divides on
//!    energy alone and `SPLIT` halves it, so it stays as small as the water lets it
//!    (`tests/why_cells_shrink.rs`). And a mass gate cannot rescue that — at 1/32 carbon a gate
//!    of 48 is extinction for an autotroph.
//!
//! Which looks like a dead end and is not, because of what `engulf_ratio` actually compares:
//! **the predator's mass against twice the victim's mass**, not their radii. So a lean world
//! does not merely fail to feed a big body — it *withholds bigness from autotrophs specifically*
//! while leaving it available to anything that eats them. Mass 48 is unreachable for a cell
//! living on dissolved carbon and perfectly reachable for one living on cells. That is
//! `docs/ZOO.md` §4's second condition — a binding constraint that does not bind everyone
//! equally — arriving for the first time as a consequence of the water rather than a dial.
//!
//! So this pairs a lean slide with a predator scaled for it and asks the question the whole
//! investigation is for: **drop it into a mature population and does it compound?**
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test lean_predator -- --ignored --nocapture
//! ```

use mm_core::census::Cohort;
use mm_core::fixed::Q10_ONE;
use mm_core::scenario::Seeding;
use mm_core::{Placement, Scenario, World};

fn root(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

/// `engulfer.mm` rescaled: `wall` on its membrane and `big` as its divide-and-danger threshold.
///
/// The shipped genome builds a wall of 200 and divides at 140, and its own header says why —
/// those were sized against prey with a p90 mass of 87 on a jammed slide. Both numbers are the
/// genome's, not the engine's, so a world with smaller prey wants a smaller predator and this
/// is that predator, with nothing else altered.
fn scaled_engulfer(wall: u8, big: u8) -> Vec<u8> {
    let source = std::fs::read_to_string(root("genomes/engulfer.mm")).expect("genome");
    assert_eq!(source.matches("IMM     200").count(), 1, "the wall constant has moved");
    assert_eq!(source.matches("IMM     140").count(), 2, "the BIG constants have moved");
    let patched = source
        .replace("IMM     200", &format!("IMM     {wall}"))
        .replace("IMM     140", &format!("IMM     {big}"));
    mm_asm::assemble(&patched).expect("assemble").bytes
}

fn asm(genome: &str) -> Vec<u8> {
    let source = std::fs::read_to_string(root(genome)).expect("genome");
    mm_asm::assemble(&source).expect("assemble").bytes
}

fn massp(world: &World, cohorts: &[Cohort], label: &str) -> (u32, i32, i32) {
    let census = world.census(cohorts);
    let Some(r) = census.cohort(label) else { return (0, 0, 0) };
    if r.cells == 0 {
        return (0, 0, 0);
    }
    let want = r.root;
    let mut m: Vec<i32> = world
        .cells()
        .iter()
        .filter(|i| mm_core::census::root_of(world.archive(), world.cells().species[*i]) == want)
        .map(|i| world.cells().mass[i] / Q10_ONE)
        .collect();
    m.sort_unstable();
    (r.cells, m[(m.len() - 1) / 2], m[(m.len() - 1) * 9 / 10])
}

#[test]
#[ignore = "a probe; run it on purpose"]
fn does_a_predator_built_for_lean_water_invade() {
    let settle: u64 = std::env::var("MM_SETTLE").ok().and_then(|s| s.parse().ok()).unwrap_or(8_000);
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(20_000);

    // (carbon divisor, predator wall, predator divide threshold).
    //
    // The stock predator at 1/1 is the control that has already failed; the rest pair a lean
    // slide with a body scaled to the prey it will actually meet there. `engulf_ratio` is 2x by
    // mass, so a threshold of `big` wants prey around `big/2` and under.
    let tries: [(i64, u8, u8); 6] = [
        (1, 200, 140),
        (16, 200, 140),
        (16, 96, 64),
        (32, 96, 64),
        (32, 64, 40),
        (64, 48, 28),
    ];

    for (carbon, wall, big) in tries {
        let text = std::fs::read_to_string(root("scenarios/predator_introduction.ron"))
            .expect("scenario");
        let mut scenario = Scenario::from_ron(&text).expect("parse");
        let structural = scenario.biology.structural_chemical;
        if carbon != 1 {
            for s in &mut scenario.seeding {
                if let Seeding::Uniform { chemical, per_square } = s {
                    if *chemical == structural {
                        *per_square = (i64::from(*per_square) / carbon) as i32;
                    }
                }
            }
        }
        let mut world = World::new(scenario).expect("world");

        let mut cohorts =
            world.place_community(&[("prey", &asm("genomes/ancestor.mm"), 24)], Placement::Spread);
        world.run(settle);
        let (settled, prey_m50, _) = massp(&world, &cohorts, "prey");

        let mut later = world.place_community(
            &[("pred", &scaled_engulfer(wall, big), 12)],
            Placement::Spread,
        );
        cohorts.append(&mut later);

        eprintln!(
            "\n=== carbon 1/{carbon}, predator wall {wall} divide {big} — into {settled} prey at mass p50 {prey_m50} ==="
        );
        eprintln!("{:>7} {:>7} {:>9} {:>7} {:>9} {:>9} {:>8}", "tick", "prey", "prey p50", "pred", "pred p50", "pred p90", "meals");
        let mut meals = 0u64;
        for step in 1..=8 {
            for _ in 0..(ticks / 8) {
                world.run(1);
                meals += u64::from(world.report().ecology.engulfed);
            }
            let (pn, pm50, _) = massp(&world, &cohorts, "prey");
            let (dn, dm50, dm90) = massp(&world, &cohorts, "pred");
            eprintln!(
                "{:>7} {:>7} {:>9} {:>7} {:>9} {:>9} {:>8}",
                settle + step * (ticks / 8),
                pn,
                pm50,
                dn,
                dm50,
                dm90,
                meals
            );
        }
    }
}
