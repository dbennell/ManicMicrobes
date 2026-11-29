//! Does storage bind at all, before anything is built to scale it?
//!
//! The proposal is a scale economy for eating: a bigger cell holds more, so it rides out the gaps
//! between sporadic meals that a smaller one starves in. That is a real and important reason size
//! pays in life — reserves scale with mass while metabolic rate scales with mass^0.75, so a big
//! animal outlasts a small one in a famine — and it is the first candidate all day that helps the
//! *intermittent feeder specifically* rather than taxing everyone and landing hardest on the
//! costliest strategy (`docs/ZOO.md` §5.2, and twice more today).
//!
//! Neither store scales with size here. `biology::interior_capacity` is a flat
//! `BASE_INTERIOR_CAPACITY` of 64 units plus whatever vacuoles a cell built, with no mass term;
//! and `cells.energy` is unbounded but soft-capped by `energy_reserve` (2,000 units) and
//! `energy_leak`, and that reserve is a constant.
//!
//! **But a bigger tank only matters to something that fills the one it has.** An ancestor's whole
//! loadout costs about 460 `Q10` a tick, so a 2,000-unit reserve is already some 4,400 ticks of
//! upkeep, and the commit that fixed the meal compartments records predators sitting "at energy
//! 490 and *rising*" — well under the cap, with the cap not in sight. If cells never fill either
//! store then scaling it with mass buys nothing at all, and this measures that before a line of
//! it is written.
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test storage_binds -- --ignored --nocapture
//! ```

use mm_core::census::{root_of, Cohort};
use mm_core::fixed::Q10_ONE;
use mm_core::{Placement, Scenario, World};

fn root(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

fn asm(genome: &str) -> Vec<u8> {
    let source = std::fs::read_to_string(root(genome)).expect("genome");
    mm_asm::assemble(&source).expect("assemble").bytes
}

/// For one lineage: cells, and the percentiles of how full each store is, in permille of that
/// cell's own ceiling. A lineage sitting at 50 permille has a tank it never touches.
fn fullness(world: &World, cohorts: &[Cohort], label: &str, reserve: i32) -> String {
    let census = world.census(cohorts);
    let Some(r) = census.cohort(label) else { return "—".into() };
    if r.cells == 0 {
        return format!("{:>6} extinct", 0);
    }
    let want = r.root;
    let (mut energy, mut interior, mut mass) = (Vec::new(), Vec::new(), Vec::new());
    for i in world.cells().iter() {
        if root_of(world.archive(), world.cells().species[i]) != want {
            continue;
        }
        mass.push(world.cells().mass[i] / Q10_ONE);
        // Energy against the soft cap it leaks above.
        energy.push(if reserve > 0 {
            ((world.cells().energy[i] as i64 * 1000) / reserve as i64) as i32
        } else {
            0
        });
        // The fullest single chemical against what the cell can hold of any one of them, which
        // is what `interior_capacity` actually bounds.
        let cap = mm_core::biology::interior_capacity(world.cells(), i).max(1);
        let most = world.cells().interior(i).iter().copied().max().unwrap_or(0);
        interior.push(((most as i64 * 1000) / cap as i64) as i32);
    }
    let p = |v: &mut Vec<i32>, q: usize| {
        v.sort_unstable();
        v[(v.len() - 1) * q / 100]
    };
    format!(
        "{:>6} {:>5} {:>5}‰{:>5}‰ {:>5}‰{:>5}‰",
        r.cells,
        p(&mut mass, 50),
        p(&mut energy, 50),
        p(&mut energy, 90),
        p(&mut interior, 50),
        p(&mut interior, 90),
    )
}

#[test]
#[ignore = "a probe; run it on purpose"]
fn does_anything_ever_fill_its_tank() {
    let settle: u64 =
        std::env::var("MM_SETTLE").ok().and_then(|s| s.parse().ok()).unwrap_or(20_000);
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(40_000);

    let text =
        std::fs::read_to_string(root("scenarios/predator_introduction.ron")).expect("scenario");
    let scenario = Scenario::from_ron(&text).expect("parse");
    let reserve = scenario.biology.metabolism.rates.energy_reserve;
    let mut world = World::new(scenario).expect("world");

    let mut cohorts =
        world.place_community(&[("prey", &asm("genomes/ancestor.mm"), 24)], Placement::Spread);
    world.run(settle);
    let mut later =
        world.place_community(&[("pred", &asm("genomes/engulfer.mm"), 12)], Placement::Spread);
    cohorts.append(&mut later);

    eprintln!(
        "\npredator_introduction, engulfer introduced at t={settle}\n\
         energy_reserve = {} whole units; interior capacity = 64 units plus vacuoles\n",
        reserve / Q10_ONE
    );
    eprintln!(
        "{:>7}  {:>40}  {:>40}",
        "tick",
        "prey    n  mass  energy p50/p90  full p50/p90",
        "pred    n  mass  energy p50/p90  full p50/p90"
    );
    for step in 1..=8 {
        world.run(ticks / 8);
        eprintln!(
            "{:>7}  {:>40}  {:>40}",
            settle + step * (ticks / 8),
            fullness(&world, &cohorts, "prey", reserve),
            fullness(&world, &cohorts, "pred", reserve),
        );
    }
    eprintln!(
        "\n  energy‰ is against the leak threshold; interior‰ is the fullest single chemical\n  \
         against what that cell can hold. A lineage far below 1000‰ on both has storage it is\n  \
         not using, and a bigger tank would buy it nothing."
    );
}
