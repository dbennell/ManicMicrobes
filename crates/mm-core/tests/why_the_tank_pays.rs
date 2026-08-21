//! Why a mass-scaled reserve tripled the predators, given that they were never hungry.
//!
//! `tests/sporadic_meals.rs` measured the effect and refuted its own rationale in the same run:
//! scaling `energy_reserve` with mass took the engulfer from 181 cells and 850 meals to 552 and
//! 4,410 on an otherwise identical slide — and the predator sat at ~1000 permille of its tank in
//! *both* arms, so it was never starving and "riding out sporadic meals" cannot be what happened.
//!
//! The hypothesis this probe tests is **parental capital**, and it comes from one line in
//! `biology::try_split`: "The daughter takes half of everything the parent has: half its mass,
//! half its energy". A tank is therefore not only what a cell survives on, it is what it can hand
//! over. A predator pinned at 2,028 units endows a daughter with 1,014; one holding 5,380 endows
//! her with 2,690. A newborn engulfer has to reach twice a prey's mass before it can eat at all —
//! `engulf_ratio` is 2x by mass — so how much capital it starts with decides whether it gets
//! there before its upkeep runs it down.
//!
//! What that predicts, and what a mean cannot show: the flat arm should carry a **poor tail** of
//! recently-divided predators that the scaled arm does not. So this reads percentiles rather than
//! a median, and counts the ones near the floor.
//!
//! # The hypothesis is refuted and the run found something worse
//!
//! There is no poor tail in either arm — every predator holds hundreds of times
//! `division_energy` throughout — so parental capital is not the mechanism.
//!
//! What the first run of this probe actually showed is that **the two arms cross**. At t=50,000
//! the scaled arm holds twelve predators, all at identical energy and identical mass 183, with
//! not one cell under age 2,000: the founders, alive, full, and never having reproduced. The flat
//! arm at the same moment holds sixty-eight and is dividing normally. That is the opposite
//! ordering to `sporadic_meals.rs`'s reading at t=80,000, where the scaled arm led 552 to 181.
//!
//! So the effect that probe reported is a **single timepoint on two curves that cross**, not a
//! clean gain — the same error that put "the engulfer stalls at eleven cells" into `docs/ZOO.md`
//! §6.2b and `tests/introduction_probe.rs`, both of which stop at t≈28,000 and both of which are
//! wrong for it. This now traces long enough to see the shape instead of sampling it.
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test why_the_tank_pays -- --ignored --nocapture
//! ```

use mm_core::census::{root_of, Cohort};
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
fn is_it_parental_capital() {
    let settle: u64 =
        std::env::var("MM_SETTLE").ok().and_then(|s| s.parse().ok()).unwrap_or(20_000);
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(90_000);

    for (label, per_mass) in [("flat tank", 0), ("tank x mass", q10(20))] {
        let text = std::fs::read_to_string(root("scenarios/predator_introduction.ron"))
            .expect("scenario");
        let mut scenario = Scenario::from_ron(&text).expect("parse");
        scenario.biology.metabolism.rates.reserve_per_mass = per_mass;
        let divide_energy = scenario.biology.division_energy;
        let mut world = World::new(scenario).expect("world");

        let mut cohorts = world
            .place_community(&[("prey", &asm("genomes/ancestor.mm"), 24)], Placement::Spread);
        world.run(settle);
        let mut later = world
            .place_community(&[("pred", &asm("genomes/engulfer.mm"), 12)], Placement::Spread);
        cohorts.append(&mut later);

        eprintln!("\n=== {label} ===");
        eprintln!(
            "{:>7} {:>6} {:>8} {:>8} {:>8} {:>9} {:>9} {:>8}",
            "tick", "pred", "energy10", "energy50", "energy90", "too poor", "young", "mass p10"
        );
        for step in 1..=9 {
            world.run(ticks / 9);
            let census = world.census(&cohorts);
            let Some(r) = census.cohort("pred") else { continue };
            if r.cells == 0 {
                eprintln!("{:>7} {:>6}  extinct", settle + step * (ticks / 9), 0);
                continue;
            }
            let want = r.root;
            let (mut energy, mut mass) = (Vec::new(), Vec::new());
            let (mut poor, mut young) = (0u32, 0u32);
            for i in world.cells().iter() {
                if root_of(world.archive(), world.cells().species[i]) != want {
                    continue;
                }
                energy.push(world.cells().energy[i]);
                mass.push(world.cells().mass[i] / Q10_ONE);
                // Cannot afford the division it is trying for. The tail the hypothesis is about.
                if world.cells().energy[i] < divide_energy {
                    poor += 1;
                }
                if world.cells().age[i] < 2_000 {
                    young += 1;
                }
            }
            energy.sort_unstable();
            mass.sort_unstable();
            let p = |v: &Vec<i32>, q: usize| v[(v.len() - 1) * q / 100] / Q10_ONE;
            eprintln!(
                "{:>7} {:>6} {:>8} {:>8} {:>8} {:>9} {:>9} {:>8}",
                settle + step * (ticks / 9),
                r.cells,
                p(&energy, 10),
                p(&energy, 50),
                p(&energy, 90),
                poor,
                young,
                mass[(mass.len() - 1) / 10],
            );
        }
        eprintln!(
            "  'too poor' is predators holding less than division_energy ({} units)",
            divide_energy / Q10_ONE
        );
    }
}
