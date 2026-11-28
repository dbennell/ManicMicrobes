//! The balance report: what the **latest** economy does, observed rather than defended.
//!
//! Every test in here used to be an assertion in the default suite — that a spike costs more to
//! carry than a mitochondrion, that the hunter cannot pay for itself, that the shipped organisms
//! reproduce, that a food web holds. Each was a statement about the *current numbers*, and so each
//! was a vote against changing them: a rebalance that moved an outcome failed CI, and the cheapest
//! way to land anything was to land it switched off. `docs/ZOO.md` §1 is what that produced.
//!
//! They are observations now. Each prints what the economy does today, the claim it used to
//! assert, and whether that claim still holds — and none of them fails. A new economy is
//! *expected* to move these; the report is how the move is seen and written down. What may not
//! move is a foundation, and those are still asserted (`CLAUDE.md`, "Test groups").
//!
//! ```text
//! cargo report        # this, the regime matrix, and nothing else
//! ```
//!
//! Every test is `#[ignore]`d: the report is read, not gated, and it belongs to the nightly run.

use std::path::Path;

use mm_core::census::CensusLog;
use mm_core::config::VmConfig;
use mm_core::organelle::{OrganelleCatalogue, OrganelleType};
use mm_core::ruleset::RulesetLibrary;
use mm_core::{MutationRates, Scenario, World, Q10_ONE};

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

fn assemble(name: &str) -> Vec<u8> {
    let path = root().join("genomes").join(name);
    let src = std::fs::read_to_string(&path).expect("genome");
    mm_asm::assemble(&src).expect("assembles").bytes
}

/// A shipped world as a front end loads it: the latest economy, its named ruleset resolved.
fn world_named(name: &str) -> Scenario {
    let mut lib = RulesetLibrary::new();
    for entry in std::fs::read_dir(root().join("rulesets")).expect("rulesets") {
        let path = entry.expect("entry").path();
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
        let text = std::fs::read_to_string(&path).expect("ruleset");
        lib.insert(&stem, &text).expect("ruleset parses");
    }
    let text = std::fs::read_to_string(root().join("scenarios").join(name)).expect("scenario");
    lib.load_scenario(&text).expect("scenario loads")
}

/// One line of the report. Never fails: the claim is printed beside what is true.
fn observe(claim: &str, holds: bool, detail: &str) {
    let mark = if holds { "holds " } else { "BROKEN" };
    println!("REPORT  {mark}  {claim}  —  {detail}");
}

fn alone(world: &mut World, genome: &str) {
    let bytes = assemble(genome);
    let mut b = world.biology().clone();
    b.mutation = MutationRates::none();
    world.set_biology(b);
    world.place_community(&[(genome, &bytes, 1)], mm_core::Placement::Spread);
}

#[test]
#[ignore = "report: the latest economy's prices, read off the catalogue"]
fn prices() {
    let cat = OrganelleCatalogue::default();
    let spike = cat.spec(OrganelleType::Spike);
    let mito = cat.spec(OrganelleType::Mitochondrion);
    let chloro = cat.spec(OrganelleType::Chloroplast);
    let lyso = cat.spec(OrganelleType::Lysosome);
    observe(
        "a spike costs more to carry than the metabolism it competes with",
        spike.upkeep > mito.upkeep && spike.upkeep > chloro.upkeep,
        &format!("spike {} / mitochondrion {} / chloroplast {}", spike.upkeep, mito.upkeep, chloro.upkeep),
    );
    observe(
        "a spike costs more to build than a chloroplast",
        spike.matter_cost(64) > chloro.matter_cost(64),
        &format!("{} against {}", spike.matter_cost(64), chloro.matter_cost(64)),
    );
    observe(
        "a lysosome is cheaper to carry than a spike",
        lyso.upkeep < spike.upkeep,
        &format!("{} against {}", lyso.upkeep, spike.upkeep),
    );

    let rules = mm_core::ruleset::Rules::default();
    let eco = &rules.biology.ecology;
    observe(
        "digestion is lossy but can repay a lysosome",
        eco.digestion_efficiency < Q10_ONE && eco.digestion_efficiency > Q10_ONE / 4,
        &format!("digestion_efficiency {}/{Q10_ONE}", eco.digestion_efficiency),
    );
    observe(
        "a corpse is worth something but not everything",
        eco.carrion_fraction > 0 && eco.carrion_fraction < Q10_ONE,
        &format!("carrion_fraction {}/{Q10_ONE}", eco.carrion_fraction),
    );
    let j = &rules.biology.junctions;
    observe(
        "joining costs less than a seeded cell is given, and forcing costs more than consent",
        j.join_base_cost < mm_core::fixed::q10(400) && j.join_forced_penalty > j.join_base_cost,
        &format!("base {} / forced {}", j.join_base_cost, j.join_forced_penalty),
    );
    let m = &rules.biology.mutation;
    let structural = m.duplication + m.inversion + m.translocation + m.insertion + m.deletion;
    observe(
        "mutation explores and inherits: every operator on, structural under a quarter, \
         a copy error rarer than one in 256 bytes",
        m.point > 0
            && m.duplication > 0
            && structural < mm_core::mutation::RATE_SCALE / 4
            && mm_core::mutation::RATE_SCALE / m.copy_error_max.max(1) > 256,
        &format!("structural {structural} / {}", mm_core::mutation::RATE_SCALE),
    );
}

#[test]
#[ignore = "report: a spike with no stomach, alone on the soup"]
fn the_hunter_alone() {
    let mut world = World::new(world_named("soup.ron")).expect("world");
    alone(&mut world, "hunter.mm");
    world.run(3_000);
    let n = world.cells().len();
    observe(
        "a spike with no lysosome cannot pay for itself",
        n < 4,
        &format!("hunter.mm reached {n} cells in 3,000 ticks from one founder"),
    );
}

#[test]
#[ignore = "report: every shipped organism, alone, across ten seeds"]
fn the_shipped_organisms_reproduce() {
    const SEEDS: [u64; 10] = [
        0x0BA1, 0x1CE5, 0x2D07, 0x3E19, 0x4F2B, 0x5A17, 0x6B29, 0x7C3B, 0x8D4D, 0x9E5F,
    ];
    const ORGANISMS: [&str; 11] = [
        "ancestor.mm",
        "drifter.mm",
        "scavenger.mm",
        "predator.mm",
        "sentinel.mm",
        "stalker.mm",
        "sponge.mm",
        "oscillator.mm",
        "engulfer.mm",
        "ghoul.mm",
        "hunter.mm",
    ];
    for name in ORGANISMS {
        let bytes = assemble(name);
        // Budgeted in expression cycles, not ticks: a long genome copies slower, and this asks
        // whether a lineage happens at all, not how fast.
        let per_cycle =
            (2 * bytes.len() as u64 + 64) / u64::from(VmConfig::DEFAULT.instr_per_tick.max(1));
        let ticks = 71 * per_cycle.max(1);
        let reached: Vec<usize> = SEEDS
            .iter()
            .map(|&slide| {
                let mut world = World::new(Scenario {
                    seed: slide,
                    ..world_named("soup.ron")
                })
                .expect("world");
                alone(&mut world, name);
                world.run(ticks);
                world.cells().len()
            })
            .collect();
        let bred = reached.iter().filter(|c| **c >= 4).count();
        observe(
            &format!("{name} reproduces alone on at least 7 of 10 seeds"),
            bred >= 7,
            &format!("{bred} of 10 over {ticks} ticks; cells per seed {reached:?}"),
        );
    }
}

#[test]
#[ignore = "report: the engulfer's body, and whether it outlives a famine"]
fn the_engulfer_affords_its_body() {
    let mut world = World::new(world_named("predator_introduction.ron")).expect("world");
    alone(&mut world, "engulfer.mm");
    let peak = |w: &World| {
        w.cells().iter().map(|i| w.cells().mass[i] / Q10_ONE).max().unwrap_or(0)
    };
    world.run(100);
    let built = peak(&world);
    world.run(1_400);
    observe(
        "the engulfer builds the bulk it needs (120) and sits out 1,500 ticks of famine",
        built >= 120 && !world.cells().is_empty(),
        &format!("peak mass {built}, {} cells at t=1,500", world.cells().len()),
    );
}

#[test]
#[ignore = "report: the food web slide, 20,000 ticks"]
fn the_food_web() {
    let mut world = World::new(world_named("predator_introduction.ron")).expect("world");
    let (a, s, c) = (assemble("ancestor.mm"), assemble("sentinel.mm"), assemble("scavenger.mm"));
    let cohorts = world.place_community(
        &[("ancestor", &a, 24), ("sentinel", &s, 6), ("scavenger", &c, 6)],
        mm_core::Placement::Spread,
    );
    let mut log = CensusLog::new();
    log.sample(world.tick_count(), world.cells(), world.archive(), &cohorts);
    for _ in 0..8 {
        world.run(2_500);
        log.sample(world.tick_count(), world.cells(), world.archive(), &cohorts);
    }
    println!("{}", log.report());
    for (label, fate) in log.fates() {
        observe(
            &format!("the {label} lineage holds over 20,000 ticks"),
            fate.held(),
            &fate.describe(),
        );
    }
}

#[test]
#[ignore = "report: every shipped world with every strategy in it, 10,000 ticks"]
fn the_library_survey() {
    let mut names: Vec<String> = std::fs::read_dir(root().join("scenarios"))
        .expect("scenarios")
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.ends_with(".ron"))
        .collect();
    names.sort();
    let genomes: Vec<(String, Vec<u8>)> =
        ["ancestor.mm", "sentinel.mm", "scavenger.mm", "engulfer.mm", "ghoul.mm"]
            .iter()
            .map(|g| ((*g).to_string(), assemble(g)))
            .collect();
    for name in names {
        let mut world = World::new(world_named(&name)).expect("world");
        let members: Vec<(&str, &[u8], u32)> = genomes
            .iter()
            .map(|(label, bytes)| (label.as_str(), bytes.as_slice(), 8u32))
            .collect();
        let cohorts = world.place_community(&members, mm_core::Placement::Spread);
        world.run(10_000);
        if world.cells().is_empty() {
            observe(&format!("{name} keeps more than one strategy"), false, "extinct");
            continue;
        }
        let census = world.census(&cohorts);
        println!("{name}:\n{}", census.report());
        observe(
            &format!("{name} keeps more than one strategy at 10,000 ticks"),
            !census.is_monoculture(950),
            "see the census above",
        );
    }
}
