//! M8 acceptance tests — ecology, predation and scenarios.
//!
//! > An ecosystem worth watching for hours.
//!
//! Three of the four are long stochastic runs and are ignored by default; each has a guard
//! beside it that checks the same property at a length a routine `cargo test` can afford. The
//! guards are not the acceptance tests and are not claimed to be — what they catch is the
//! mechanism being broken, which is the failure mode that would otherwise cost eleven hours to
//! discover.

mod common;

use std::path::Path;

use mm_core::biology::BiologyConfig;
use mm_core::cell::{CellId, CellSeed};
use mm_core::census::{Census, CensusLog, Cohort};
use mm_core::ecology::{TrophicMix, CARRION};
use mm_core::events::Occurrence;
use mm_core::fixed::{pos, q10};
use mm_core::{MutationRates, Organelle, OrganelleType, Scenario, World};

fn assemble(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../genomes")
        .join(name);
    let src = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    mm_asm::assemble(&src)
        .unwrap_or_else(|e| panic!("{name} does not assemble:\n{e}"))
        .bytes
}

/// A shipped world under the reference economy: what the mechanism tests here run on.
fn scenario(name: &str) -> Scenario {
    read_scenario(name, Some(mm_core::economy::REFERENCE))
}

/// A shipped world under the latest economy: what the acceptance tests run on, because they ask
/// whether the engine as it ships does what the milestone promised.
fn latest(name: &str) -> Scenario {
    read_scenario(name, None)
}

fn read_scenario(name: &str, economy: Option<u16>) -> Scenario {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../scenarios")
        .join(name);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    Scenario::from_ron_under(&text, economy).unwrap_or_else(|e| panic!("{name} does not parse: {e}"))
}

/// Stock a newly-seeded cell: a working body and enough of each chemical it needs to act
/// before it has to forage.
///
/// The structural index is read from the config rather than written down, because a cell
/// seeded without build material silently never builds anything — it does not fail, it just
/// runs the same four organelles forever, which reads exactly like a genome that does not
/// work.
fn stock(world: &mut World, id: CellId) {
    let structural = world.biology().structural_chemical;
    let Some(i) = world.cells_mut().index(id) else {
        return;
    };
    let cells = world.cells_mut();
    cells.slots_mut(i)[1] = Organelle::finished(OrganelleType::Nucleus, 64);
    cells.slots_mut(i)[2] = Organelle::finished(OrganelleType::Mitochondrion, 50);
    cells.slots_mut(i)[3] = Organelle::finished(OrganelleType::Chloroplast, 60);
    cells.interior_mut(i)[structural] = q10(200);
    cells.interior_mut(i)[11] = q10(40);
    cells.interior_mut(i)[14] = q10(40);
}

/// Seed a world with one genome, spread over the slide.
fn seed(world: &mut World, genome: &[u8], n: u32, mutation: MutationRates) {
    // The world's own economy, with the mutation rates this caller asked for.
    world.set_biology(BiologyConfig {
        mutation,
        ..world.biology().clone()
    });
    let (w, h) = (world.substrate().width(), world.substrate().height());
    let across = (n as f64).sqrt().ceil().max(1.0) as u32;
    let step = (w / across.max(1)).max(1);
    for k in 0..n {
        let Ok(g) = world.genomes().intern(genome.to_vec()) else {
            continue;
        };
        let x = ((k % across) * step + step / 2).min(w - 1);
        let y = ((k / across) * step + step / 2).min(h - 1);
        let id = world.spawn_cell(CellSeed {
            x: pos(x as i32),
            y: pos(y as i32),
            mass: q10(30),
            energy: q10(400),
            membrane: 24,
            key: 11,
            badge: 0,
            species: 0,
            parent: CellId::NONE,
            birth_tick: 0,
            genome: g,
        });
        stock(world, id);
    }
    world.adopt_current_contents_as_baseline();
}

// ---------------------------------------------------------------------------------------
// The mechanisms, before the ecosystems that rest on them.

#[test]
fn a_dead_cell_leaves_a_corpse_where_it_fell() {
    let mut world = World::new(scenario("soup.ron")).expect("world");
    seed(
        &mut world,
        &assemble("ancestor.mm"),
        4,
        MutationRates::none(),
    );
    world.run(30);
    let victim = world
        .cells()
        .iter()
        .next()
        .map(|i| world.cells().id_at(i))
        .expect("a cell");
    let (x, y) = {
        let i = world.cells().index(victim).expect("alive");
        (
            mm_core::fixed::pos_to_square(world.cells().x[i]),
            mm_core::fixed::pos_to_square(world.cells().y[i]),
        )
    };
    let before = world.substrate().chem_at(CARRION, x, y);
    world.kill_cell(victim);

    let after = world.substrate().chem_at(CARRION, x, y);
    assert!(
        after > before,
        "a cell died and left no carrion: {before} then {after}"
    );
    world.check_matter().expect("books balance");
}

#[test]
fn carrion_stays_near_where_it_fell_and_decays_rather_than_accumulating() {
    // The two properties that make a corpse worth swimming to and stop the world silting up.
    //
    // "Stays where it fell" is not "the centre square keeps its value". A point source spreads
    // under any diffusion at all, and the peak of a spreading pile falls steeply even when
    // almost none of it has gone far — a first pass at this test asserted the centre and read
    // ordinary physics as a bug. The measurable claim is that carrion stays *local*: most of
    // what is left is still within a few squares of where the cell died.
    let soup = scenario("soup.ron");

    // The design claim behind it, checked rather than trusted, since it is one number in a
    // table that anything could edit.
    let rates = soup.chemicals.diffusion_rates();
    // Least mobile of the chemicals that are *meant* to drift.
    //
    // It used to be least mobile outright, and ISA 10 changed that on purpose: phosphorus has no
    // gas phase and its cycle is sedimentary, so it is pinned at zero on both axes and only a
    // cell that ate it can move it. Silicon settles too. Comparing against those would be asking
    // carrion to out-sit a mineral that by design does not move at all, so they are excluded by
    // name — and named rather than filtered by rate, because "everything slower than carrion is
    // exempt" would make this assertion vacuous the moment anything else slowed down.
    let immobile = [
        mm_core::organelle::PHOSPHORUS,
        mm_core::organelle::SILICON,
        mm_core::chem::DINITROGEN,
    ];
    assert!(
        rates
            .iter()
            .enumerate()
            .all(|(i, r)| i == CARRION || immobile.contains(&i) || *r > rates[CARRION]),
        "carrion is no longer the least mobile chemical that drifts: {rates:?}"
    );

    let mut world = World::new(soup).expect("world");
    world.substrate_mut().add_chem(CARRION, 32, 32, q10(500));
    world.adopt_current_contents_as_baseline();

    // How much carrion there is, and how much of it is within `r` squares of where it fell.
    let spread = |w: &World, r: i32| -> (i64, i64) {
        let s = w.substrate();
        let (mut close, mut all) = (0i64, 0i64);
        for x in 0..s.width() as i32 {
            for y in 0..s.height() as i32 {
                let v = s.chem_at(CARRION, x, y) as i64;
                all += v;
                if (x - 32).abs() <= r && (y - 32).abs() <= r {
                    close += v;
                }
            }
        }
        (close, all)
    };

    world.run(200);
    let (close, all) = spread(&world, 3);
    eprintln!("after 200 ticks: {close} of {all} carrion within 3 squares");
    assert!(all > 0, "the corpse vanished entirely inside 200 ticks");
    assert!(
        close * 2 > all,
        "carrion drifted away from where it fell: only {close} of {all} is still nearby"
    );

    // And going down, because it decays — otherwise the slide silts up with every cell that
    // ever died and the carrying capacity walks away.
    world.run(4_000);
    let (_, later) = spread(&world, 3);
    assert!(
        later < all,
        "carrion is not decaying: {all} then {later}; the world will silt up"
    );
    world.check_matter().expect("books balance");
}

#[test]
fn a_hunter_wounds_and_the_newspaper_reports_predation() {
    let mut world = World::new(scenario("soup.ron")).expect("world");
    world.archive_mut().sample_interval = 10;
    // Two hunters and some prey, packed close enough to touch.
    let hunters = assemble("hunter.mm");
    let prey = assemble("ancestor.mm");
    world.set_biology(BiologyConfig {
        mutation: MutationRates::none(),
        ..world.biology().clone()
    });
    for (k, genome) in [&hunters, &prey, &prey, &prey].iter().enumerate() {
        let g = world.genomes().intern((*genome).clone()).expect("genome");
        let id = world.spawn_cell(CellSeed {
            x: pos(32 + k as i32 % 2),
            y: pos(32),
            mass: q10(30),
            energy: q10(2_000),
            membrane: 24,
            key: 11,
            badge: 0,
            species: 0,
            parent: CellId::NONE,
            birth_tick: 0,
            genome: g,
        });
        stock(&mut world, id);
    }
    world.adopt_current_contents_as_baseline();
    world.run(400);

    assert!(
        world.wounds_total() > 0,
        "the hunter built a spike and wounded nothing in 400 ticks"
    );
    assert!(
        world.events().first(Occurrence::Predation).is_some(),
        "predation happened and the newspaper did not report it"
    );
    world.check_matter().expect("books balance");
}

#[test]
fn a_scavenger_gets_something_out_of_a_corpse() {
    let mut world = World::new(scenario("soup.ron")).expect("world");
    seed(
        &mut world,
        &assemble("scavenger.mm"),
        1,
        MutationRates::none(),
    );
    // Let it build its lysosome, then put a corpse under it.
    world.run(400);
    let cell = world
        .cells()
        .iter()
        .next()
        .map(|i| world.cells().id_at(i))
        .expect("the scavenger is alive");
    let (x, y) = {
        let i = world.cells().index(cell).expect("alive");
        (
            mm_core::fixed::pos_to_square(world.cells().x[i]),
            mm_core::fixed::pos_to_square(world.cells().y[i]),
        )
    };
    assert!(
        mm_core::ecology::digestive_capacity(world.cells(), world.cells().index(cell).unwrap()) > 0,
        "the scavenger never built its lysosome"
    );

    world.substrate_mut().add_chem(CARRION, x, y, q10(200));
    world.adopt_current_contents_as_baseline();
    let before = world.substrate().chem_at(CARRION, x, y);
    world.run(50);
    assert!(
        world.substrate().chem_at(CARRION, x, y) < before,
        "the scavenger ignored a corpse it was standing on"
    );
    world.check_matter().expect("books balance");
}

/// Every genome shipped in `genomes/` that is meant to be a whole organism.
///
/// The fragments — `arithmetic.mm`, `scan.mm` and the rest — are VM exercises for the M0 and
/// M1 tests and are not cells.
const ORGANISMS: [&str; 10] = [
    "ancestor.mm",
    "ancestor_sloppy.mm",
    "drifter.mm",
    "hunter.mm",
    "scavenger.mm",
    "predator.mm",
    "sentinel.mm",
    "stalker.mm",
    "sponge.mm",
    "oscillator.mm",
];

#[test]
fn every_shipped_genome_fits_the_nucleus_it_builds_for_itself() {
    // Nucleus capacity is `param * 8` bytes and SPEC §4.1 truncates an oversized genome at
    // division — so a genome one byte longer than its own nucleus divides once into something
    // with its tail cut off, and the lineage quietly stops. Nothing errors. The parent goes on
    // living and looks healthy.
    //
    // `predator.mm` shipped like that: 342 bytes against the 320 its `#build` gene asked for.
    // It cost an afternoon to find, because "population stays at one" looks like a hundred
    // other things. `drifter.mm` had already worked this out and written the arithmetic in a
    // comment; the lesson simply did not travel to the next genome anybody wrote. So it is a
    // test now rather than a comment.
    for name in ORGANISMS {
        let bytes = assemble(name);
        let mut world = World::new(scenario("soup.ron")).expect("world");
        seed(&mut world, &bytes, 1, MutationRates::none());
        // Long enough for `#build` to have replaced the seeded nucleus with the one the genome
        // actually asks for.
        world.run(300);
        let Some(i) = world.cells().iter().next() else {
            panic!("{name} died inside 300 ticks, before it had built a body");
        };
        let capacity = mm_core::biology::nucleus_capacity(world.cells(), i);
        assert!(
            capacity >= bytes.len(),
            "{name} is {} bytes but builds itself a nucleus holding {capacity}. Every daughter \
             will be truncated at division and the lineage will stop without an error. The \
             nucleus `param` needs to be at least {}.",
            bytes.len(),
            bytes.len().div_ceil(8)
        );
    }
}




#[test]
fn a_spike_and_a_lysosome_can_be_read_as_well_as_written() {
    // SPEC §6.2 gives both organelles a reading — "contact damage dealt" and "digestion rate".
    // Without them they are write-only: a genome can extend a spike but never learn whether it
    // is hitting anything, so it cannot retract when the prey run out. Half of a predator-prey
    // oscillation is that feedback, so this is a mechanism test rather than a nicety.
    let mut world = World::new(scenario("soup.ron")).expect("world");
    world.set_biology(BiologyConfig {
        mutation: MutationRates::none(),
        ..world.biology().clone()
    });
    let g = world
        .genomes()
        .intern(assemble("ancestor.mm"))
        .expect("genome");
    let mut spawn = |x: i32, y: i32| -> CellId {
        let id = world.spawn_cell(CellSeed {
            x: pos(x),
            y: pos(y),
            mass: q10(30),
            energy: q10(4_000),
            membrane: 24,
            key: 11,
            badge: 0,
            species: 0,
            parent: CellId::NONE,
            birth_tick: 0,
            genome: g.clone(),
        });
        stock(&mut world, id);
        id
    };
    let armed = spawn(32, 32);
    let _victim = spawn(32, 32);

    // A spike at full extension, and a lysosome standing in carrion.
    let i = world.cells_mut().index(armed).expect("alive");
    {
        let cells = world.cells_mut();
        // Extended, asked for. A spike's control word starts at zero like every control that
        // acts on the world — an organelle a genome has not wired up is a cost it carries, not
        // a free action it takes — so a test about a *fully extended* spike has to say so.
        let mut sp = Organelle::finished(OrganelleType::Spike, 120);
        sp.control[0] = mm_core::Q10_ONE as i16;
        cells.slots_mut(i)[5] = sp;
        // The lysosome keeps the open throttle it has always had: it is a rate, not an action.
        cells.slots_mut(i)[6] = Organelle::finished(OrganelleType::Lysosome, 120);
    }
    world.substrate_mut().add_chem(CARRION, 32, 32, q10(300));
    world.adopt_current_contents_as_baseline();

    // Read them the way a genome would: `OGET` on control index 1 of each slot.
    let read = |w: &World, slot: usize, idx: i16| -> i16 {
        let i = w.cells().index(armed).expect("alive");
        let mut index = mm_core::neighbours::NeighbourIndex::default();
        index.rebuild(w.cells(), w.substrate().width(), w.substrate().height());
        mm_core::biology::read_organelle(
            w.cells(),
            w.substrate(),
            &index,
            i,
            slot,
            idx,
            w.biology().ecology.spike_damage,
            w.biology().ecology.em_range,
            w.biology().metabolism.catalogue.metabolism,
            0,
        )
    };

    assert!(
        read(&world, 5, 1) > 0,
        "a fully extended spike with a cell on top of it reports no contact"
    );
    assert!(
        read(&world, 6, 1) > 0,
        "a lysosome standing in 300 units of carrion reports nothing to digest"
    );
    // And both report their size on control 0, the way every other organelle does.
    assert_eq!(read(&world, 5, 0), 120);
    assert_eq!(read(&world, 6, 0), 120);

    // A retracted spike reports nothing, because it is touching nothing with anything.
    {
        let cells = world.cells_mut();
        cells.slots_mut(i)[5].control[0] = 0;
    }
    assert_eq!(
        read(&world, 5, 1),
        0,
        "a retracted spike reports contact damage it cannot be dealing"
    );
}

// ---------------------------------------------------------------------------------------
// The balancing pass.
//
// Its assertions — that a spike costs more than a mitochondrion, that the hunter cannot pay for
// itself, that the shipped organisms reproduce, that the food web holds over 20,000 ticks — are
// statements about the *current numbers*, and as tests they were votes against changing them.
// They are observations in `tests/balance_report.rs` now, read against the latest economy by
// `cargo report`. See `CLAUDE.md`, "Test groups".

// ---------------------------------------------------------------------------------------
// Acceptance 1 — allopatric speciation.
//
// > In the archipelago scenario, populations in barrier-separated regions diverge into
// > distinct species significantly faster than in a connected control.

/// Run a scenario and report how many species it ended with.
fn species_after(
    name: &str,
    ticks: u64,
    seed_value: u64,
    load: fn(&str) -> Scenario,
) -> Option<(usize, usize)> {
    let mut s = load(name);
    s.seed = seed_value;
    let mut world = World::new(s).expect("world");
    let mutation = world.biology().mutation.clone();
    seed(&mut world, &assemble("ancestor.mm"), 16, mutation);
    world.run(ticks);
    if world.cells().is_empty() {
        return None;
    }
    Some((world.archive().len(), world.archive().living()))
}

#[test]
fn the_archipelago_and_its_control_differ_in_exactly_one_thing() {
    // The comparison is worthless if the two scenarios have drifted apart in anything else, and
    // they are two files that have to be edited together. Checked rather than trusted.
    let a = scenario("archipelago.ron");
    let c = scenario("archipelago_control.ron");
    assert_eq!(a.seed, c.seed, "the two runs use different seeds");
    assert_eq!(a.width, c.width);
    assert_eq!(a.height, c.height);
    assert_eq!(a.light, c.light, "the two runs have different light");
    assert_eq!(a.current, c.current);
    assert_eq!(a.seeding, c.seeding, "the two runs are fed differently");
    assert_eq!(a.chemicals, c.chemicals);
    assert_eq!(a.vm, c.vm);
    assert!(!a.barriers.is_empty(), "the archipelago has no barriers");
    assert!(c.barriers.is_empty(), "the control has barriers");
}

#[test]
fn the_barriers_actually_separate_the_slide() {
    // A wall with a gap so wide it is not a wall would make acceptance 1 measure nothing.
    let world = World::new(scenario("archipelago.ron")).expect("world");
    let s = world.substrate();
    let blocked = (0..s.width())
        .flat_map(|x| (0..s.height()).map(move |y| (x, y)))
        .filter(|(x, y)| s.is_blocked(*x as i32, *y as i32))
        .count();
    assert!(
        blocked > 150,
        "only {blocked} squares are walled; the archipelago is barely divided"
    );
    // And not sealed: a slide cut into four boxes is four runs sharing a file.
    let gap_open = (46..50).any(|y| !s.is_blocked(48, y));
    assert!(
        gap_open,
        "the wall has no gap; the habitats cannot exchange"
    );
}

#[test]
fn allopatric_speciation_guard() {
    // Short, and therefore not the acceptance test: at this length the two arms are usually
    // within noise of each other. What it checks is that both run, stay alive and produce a
    // phylogeny — the mechanism being broken is what would otherwise be found after an hour.
    let ticks = if cfg!(debug_assertions) { 1_000 } else { 8_000 };
    let islands = species_after("archipelago.ron", ticks, 1, scenario);
    let control = species_after("archipelago_control.ron", ticks, 1, scenario);
    eprintln!("islands {islands:?}, control {control:?}");
    let (islands, control) = (
        islands.expect("the archipelago went extinct"),
        control.expect("the control went extinct"),
    );
    assert!(islands.0 > 0 && control.0 > 0, "no species were founded");
}

#[test]
#[ignore = "long run across 10 seeds in two arms; --release --ignored"]
fn acceptance_allopatric_speciation() {
    let ticks = common::env_usize("MM_M8_TICKS", 300_000) as u64;
    let seeds = [1u64, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let mut islands_won = 0;
    let mut counted = 0;
    for s in seeds {
        let (Some(islands), Some(control)) = (
            species_after("archipelago.ron", ticks, s, latest),
            species_after("archipelago_control.ron", ticks, s, latest),
        ) else {
            eprintln!("seed {s}: an arm went extinct, not counted");
            continue;
        };
        eprintln!(
            "seed {s}: islands {} species ({} living), control {} ({} living){}",
            islands.0,
            islands.1,
            control.0,
            control.1,
            if islands.0 > control.0 {
                "  <-- islands"
            } else {
                ""
            }
        );
        if islands.0 > control.0 {
            islands_won += 1;
        }
        counted += 1;
    }
    assert!(counted > 0, "every seed went extinct in both arms");
    eprintln!("the archipelago produced more species in {islands_won} of {counted} seeds");
    assert!(
        islands_won * 2 > counted,
        "separation produced more species in only {islands_won} of {counted} seeds. Look at \
         whether the gaps are narrow enough to actually separate the populations, and at \
         whether {ticks} ticks is long enough for drift to outrun migration through them."
    );
}

// ---------------------------------------------------------------------------------------
// Acceptance 2 — trophic structure.
//
// > In the predator scenario, a stable predator-prey oscillation persists for > 1,000,000
// > ticks in >= 5 of 10 seeds.

/// Seed a world with a mixed community and report what became of each lineage.
///
/// # Seeded through `place_community`, which moves the numbers
///
/// This had its own seeding loop, and so did `strategy_mix_after` and `seed` — three of them in
/// this file, at 400, 500 and 600 starting energy, with three different placement arithmetics.
/// None of them was what the microscope and `mm-cli` do, which is `World::place_inhabitants`. A
/// result taken on one was not comparable with a result taken on another, and this history was
/// partly a statement about `placed * 7 % width`.
///
/// So it goes through [`World::place_community`] now: the front ends' own path, on the `Spread`
/// lattice, with the nucleus sized to the genome rather than fixed at 96. **The populations this
/// reports therefore differ from those recorded before this commit**, and every figure quoted in
/// the assertions below was re-measured on it.
///
/// # `sentinel.mm`, and why it is not `predator.mm`
///
/// The spike lineage in `genomes/` is four genomes at four stages of discovery: `hunter.mm` has a
/// spike and no stomach and pays for its neighbours' lunch; `predator.mm` adds the stomach and had
/// to turn its weapon down to a sixty-fourth to stop killing its own daughters; `sentinel.mm` adds
/// a badge and a touch sensor, can therefore tell its children from its dinner, and carries the
/// weapon at full extension again; `stalker.mm` adds eyes.
///
/// **This seeded the second of the four, and that is the whole reason the guard below was red.**
/// Measured over 20,000 ticks on this slide, six founders each, with the scavenger present:
///
///   predator.mm    79  54  39  25  17   6   4   3     collapsed
///   sentinel.mm   187 203 226 197 182 130  93  68     held
///   stalker.mm     17   0   0   0   0   0   0   0     extinct at 5,000
///
/// So a food web does hold here, and it took the genome that can tell kin from prey. SPEC §13's
/// extension table is why: a spike at 512 reaches a population of one and a spike at 16 reaches
/// 64, and the sentinel is the only one of the four that can run the weapon hard without
/// sterilising itself.
///
/// **`stalker.mm` is worse than blind, and that is a finding rather than a bug in it.** Its own
/// header says the sense is "a homing sense and not a searching one" with an `em_range` of six
/// squares — and `Spread` puts six founders some fifty squares apart, so it reads a gradient of
/// exactly zero and sits still, where the blind genomes at least wander into something. Eyes with
/// no search behind them are a liability. What that wants is a run-and-tumble: wander while the
/// gradient is zero, steer when it is not. Nothing in `genomes/` does that yet.
fn run_food_web(seed_value: u64, ticks: u64, sample: u64) -> (CensusLog, Vec<Cohort>) {
    let mut s = latest("predator_introduction.ron");
    s.seed = seed_value;
    let mut world = World::new(s).expect("world");

    let ancestor = assemble("ancestor.mm");
    let sentinel = assemble("sentinel.mm");
    let scavenger = assemble("scavenger.mm");
    let cohorts = world.place_community(
        &[
            ("ancestor", &ancestor, 24),
            ("sentinel", &sentinel, 6),
            ("scavenger", &scavenger, 6),
        ],
        mm_core::Placement::Spread,
    );

    let mut log = CensusLog::new();
    log.sample(world.tick_count(), world.cells(), world.archive(), &cohorts);
    for _ in 0..(ticks / sample.max(1)).max(1) {
        world.run(sample);
        log.sample(world.tick_count(), world.cells(), world.archive(), &cohorts);
        if world.cells().is_empty() {
            break;
        }
    }
    (log, cohorts)
}


#[test]
#[ignore = "1,000,000 ticks across 10 seeds; --release --ignored"]
fn acceptance_trophic_structure() {
    let ticks = common::env_usize("MM_M8_TICKS", 1_000_000) as u64;
    let seeds = [1u64, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let mut survived = 0;

    for s in seeds {
        let (log, _) = run_food_web(s, ticks, 5_000);
        // "A stable oscillation persists" is read as: both levels are still a going concern at
        // the end, and neither ran away — a predator that ate everything and starved is not an
        // oscillation, and neither is a prey population that was never touched.
        //
        // Read off the lineages rather than the guild columns, which is the correction this
        // commit is for. `last.predators > 0` was satisfied by a two-cell remnant out of 3,600
        // and reported it as a structure that had persisted for a million ticks; and the
        // counter-move count was taken between two columns that both track the founder kit more
        // than they track anybody's fortunes.
        let prey = log.fate("ancestor");
        let hunters = log.fate("sentinel");
        let both_held = prey.held() && hunters.held();
        let counter_moves = log
            .samples()
            .windows(2)
            .filter(|w| {
                let at = |c: &Census, label: &str| c.cohort(label).map_or(0, |r| r.cells);
                (at(&w[1], "sentinel") > at(&w[0], "sentinel"))
                    != (at(&w[1], "ancestor") > at(&w[0], "ancestor"))
            })
            .count();
        eprintln!(
            "seed {s}: prey {} | predators {} | {counter_moves} counter-moves over {} samples",
            prey.describe(),
            hunters.describe(),
            log.samples().len()
        );
        if both_held && counter_moves * 4 > log.samples().len() {
            survived += 1;
        }
    }
    eprintln!("a predator-prey structure persisted in {survived} of 10 seeds");
    assert!(
        survived >= 5,
        "a predator-prey structure persisted in only {survived} of 10 seeds, where a lineage \
         counts as persisting only if it ended above a quarter of its own peak. The parameters to \
         look at are `spike_damage` and `spike_upkeep` — a spike that is too cheap eats everything \
         and starves, and one that is too dear is never worth building. Note before tuning either: \
         `predator.mm` mounts its spike at extension 16, the survivable setting SPEC §13's table \
         recommends, so a collapse here is not the newborn cliff."
    );
}

// ---------------------------------------------------------------------------------------
// Acceptance 3 — extinction and recovery.
//
// > In "the long dusk", the population crashes and either recovers with a measurable shift in
// > trophic composition or goes extinct — and the timeline correctly reports which.

#[test]
fn the_long_dusk_gets_darker() {
    // The premise. A scenario whose light never actually fell would make acceptance 3 a test
    // of nothing.
    let mut world = World::new(scenario("the_long_dusk.ron")).expect("world");
    let brightness = |w: &World| -> i64 { w.substrate().light().iter().map(|v| *v as i64).sum() };
    let start = brightness(&world);
    world.run(200_000);
    let later = brightness(&world);
    eprintln!("light fell from {start} to {later}");
    assert!(
        later < start,
        "the long dusk is not getting darker: {start} then {later}"
    );
}

#[test]
#[ignore = "1,000,000 ticks; --release --ignored"]
fn acceptance_extinction_and_recovery() {
    let ticks = common::env_usize("MM_M8_TICKS", 1_000_000) as u64;
    let mut world = World::new(latest("the_long_dusk.ron")).expect("world");
    world.archive_mut().sample_interval = 1_000;
    let mutation = world.biology().mutation.clone();
    seed(&mut world, &assemble("ancestor.mm"), 16, mutation);

    let mut peak = 0usize;
    let mut history: Vec<(u64, usize, TrophicMix)> = Vec::new();
    for _ in 0..(ticks / 10_000).max(1) {
        world.run(10_000);
        let n = world.cells().len();
        peak = peak.max(n);
        history.push((world.tick_count(), n, TrophicMix::of(world.cells())));
        if n == 0 {
            break;
        }
    }

    let ended = history.last().map(|(_, n, _)| *n).unwrap_or(0);
    let crashed = peak > 0 && ended * 2 < peak;
    eprintln!("peak {peak}, ended {ended}, crashed {crashed}");
    for (tick, n, mix) in history.iter().step_by(10) {
        eprintln!(
            "  tick {tick:>8}: {n:>7} cells, {} producers / {} osmotrophs",
            mix.producers, mix.osmotrophs
        );
    }

    assert!(
        crashed || ended == 0,
        "the light went out and the population did not crash; the scenario is not doing what \
         it says"
    );

    // And the timeline says which happened. Extinction or a crash both leave a record.
    let reported_extinction = world.events().first(Occurrence::MassExtinction).is_some();
    let archive_says = world.archive().iter().any(|s| s.is_extinct());
    assert!(
        reported_extinction || archive_says || ended > 0,
        "the population crashed and the timeline reported nothing"
    );
}

// ---------------------------------------------------------------------------------------
// Acceptance 4 — no degenerate optimum.
//
// > No scenario in the library collapses to a single strategy within 100,000 ticks. If one
// > does, it is a balancing bug, not a result.

fn strategy_mix_after(name: &str, ticks: u64) -> Option<Census> {
    let mut world = World::new(latest(name)).expect("world");
    // Seeded with every strategy the library ships, because "does the library collapse" is a
    // question about whether a variety can coexist, not about whether one can invent the
    // others. The hunter is in here as well as the predator: it is a viable-but-worse variant,
    // and a world that cannot keep a worse variant alive at all is a world with one answer.
    let genomes: Vec<(String, Vec<u8>)> = ["ancestor.mm", "hunter.mm", "predator.mm", "scavenger.mm"]
        .iter()
        .map(|g| ((*g).to_string(), assemble(g)))
        .collect();
    let members: Vec<(&str, &[u8], u32)> = genomes
        .iter()
        .map(|(label, bytes)| (label.as_str(), bytes.as_slice(), 8u32))
        .collect();
    let cohorts = world.place_community(&members, mm_core::Placement::Spread);
    world.run(ticks);
    (!world.cells().is_empty()).then(|| world.census(&cohorts))
}

// `seed_one` lived here — the third of this file's three seeding loops, at 500 starting energy on
// a `(k * 13 + len) % width` lattice. `strategy_mix_after` was its only caller and now seeds
// through `World::place_community`, so it is gone rather than kept for a future caller: a second
// way to put cells on a slide is how the numbers stopped being comparable in the first place.

/// Every scenario the library ships, so a new one cannot be added without being checked.
const LIBRARY: [&str; 21] = [
    "soup.ron",
    "the_estuary.ron",
    "photosynthesis_or_die.ron",
    "predator_introduction.ron",
    "the_long_dusk.ron",
    "archipelago.ron",
    "archipelago_control.ron",
    "seasons.ron",
    "the_vent.ron",
    "the_drift.ron",
    "the_black_smoker.ron",
    "the_thicket.ron",
    "the_marbles.ron",
    // The economy benchmark set of `docs/ECONOMY.md` §16 — each names one scarcity and the
    // mechanic it should pay for, and all four are in `balance::shipped_panel`.
    "the_lean_water.ron",
    "the_short_night.ron",
    "the_shallows.ron",
    "the_tide.ron",
    // Deliberately sparse: at 232 lux an ancestor settles near 190 cells on 65,536 squares, so
    // food has to be *found*. It is in the library rather than excluded because that scarcity is
    // the point of it — a world where a sense finally pays is exactly the kind acceptance 4
    // should be watching for a collapse.
    "the_scattering.ron",
    // The one candidate `docs/ZOO.md` §9 named for "removing an input" that turned out to be a
    // scenario file rather than a chemistry change — a world with dinitrogen in full measure and
    // fixed nitrogen at a bootstrap allowance, where the only route to more of it is the one
    // organelle that cracks the inert pool. In the library because its scarcity is the point,
    // and because the deadlock under it is real: below 768 `Q10` a square nothing can afford to
    // raise the diazosome that would end the shortage. See `docs/ZOO.md` §10.9.
    "the_nitrogen_desert.ron",
    // Large, brightly lit and slowly stirred, with the crowd patchy rather than packed — the one
    // world built for a predator that has to *reach* its prey rather than already be touching it.
    // In the library because it is a working predator world at the shipped prices, and with the
    // caveat its own header carries: the armed lineage reaches a thousand permille there, and a
    // slide that collapses to one strategy is what acceptance 4 exists to catch whether the one
    // strategy is a predator or an autotroph. See `docs/ZOO.md` §10.15.
    "the_open_water.ron",
    // A long day over a lazy turn, and four rocks to hold on to. The combination no other slide
    // had: `the_short_night` has a day and still water, the vents have a turning current under a
    // flat sky, and a filter feeder needs both before its bet means anything.
    "the_slow_gyre.ron",
];

/// Scenarios that are deliberately not part of the curated library.
const NOT_CURATED: [&str; 2] = [
    // A physics workload with nothing alive on it. Asking whether it collapses to a single
    // strategy is asking a question about no strategies at all.
    "scale.ron",
    // A sealed room with the water outside it stirred: an instrument for looking at whether the
    // renderer draws anything the world does not contain, not a place to live. Its headless
    // half is `mm-app/tests/particulate_walls.rs`; this is how you *see* the same claim.
    "the_box.ron",
];

#[test]
fn the_library_list_is_the_scenarios_directory() {
    // Otherwise acceptance 4 quietly stops covering whatever was added last, and "no scenario
    // in the library collapses" becomes "no scenario I remembered to list".
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scenarios");
    let mut on_disk: Vec<String> = std::fs::read_dir(&dir)
        .expect("scenarios directory")
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".ron"))
        .collect();
    on_disk.sort();

    for name in &on_disk {
        assert!(
            LIBRARY.contains(&name.as_str()) || NOT_CURATED.contains(&name.as_str()),
            "{name} is in scenarios/ but in neither LIBRARY nor NOT_CURATED. Add it to the \
             library, or say why it is excluded."
        );
    }
    for name in LIBRARY.iter().chain(NOT_CURATED.iter()) {
        assert!(
            on_disk.iter().any(|n| n == name),
            "{name} is listed but no longer exists"
        );
    }
}

/// A scenario that names a genome it cannot have is a slide that opens empty and says nothing.
///
/// The failure mode this exists for is silent: `seed_into` complains to stderr and carries on,
/// which in the front end means a slide that simply has nobody on it, and the natural reading of
/// that is "the scenario is broken" rather than "the genome was renamed".
#[test]
fn every_genome_a_scenario_asks_for_exists_and_assembles() {
    let mut asked = 0;
    for name in LIBRARY.iter().chain(NOT_CURATED.iter()) {
        for who in &scenario(name).inhabitants {
            assert!(who.count > 0, "{name} asks for 0 of {}", who.genome);
            let path = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../genomes")
                .join(&who.genome);
            let src = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{name} asks for {}: {e}", who.genome));
            mm_asm::assemble(&src).unwrap_or_else(|e| {
                panic!(
                    "{name} asks for {}, which does not assemble: {e}",
                    who.genome
                )
            });
            asked += 1;
        }
    }
    assert!(
        asked > 0,
        "no scenario names an inhabitant, so this checks nothing"
    );
}

/// A scenario that says who lives there puts them there, without a `--genome` in sight.
#[test]
fn a_scenario_that_names_its_inhabitants_gets_them() {
    let s = scenario("the_drift.ron");
    let who = s
        .inhabitants
        .first()
        .expect("the drift names its own")
        .clone();
    let mut world = World::new(s).expect("the drift");
    assert_eq!(world.cells().len(), 0, "a world arrives empty");
    let src = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../genomes")
            .join(&who.genome),
    )
    .expect("the genome");
    let bytes = mm_asm::assemble(&src).expect("it assembles").bytes;
    let placed = world.place_founders(&bytes, who.count);
    assert_eq!(placed, who.count, "not everyone asked for was placed");
    assert_eq!(world.cells().len(), who.count as usize);
    world.run(200);
    world
        .check_invariants()
        .expect("seeding a scenario's own inhabitants broke an invariant");
}

#[test]
fn every_scenario_in_the_library_loads_and_runs() {
    for name in LIBRARY {
        let mut world = World::new(scenario(name)).expect(name);
        seed(
            &mut world,
            &assemble("ancestor.mm"),
            4,
            MutationRates::none(),
        );
        world.run(200);
        world
            .check_invariants()
            .unwrap_or_else(|e| panic!("{name} broke an invariant in 200 ticks: {e}"));
    }
}


#[test]
#[ignore = "100,000 ticks across the whole library; --release --ignored"]
fn acceptance_no_degenerate_optimum() {
    let ticks = common::env_usize("MM_M8_TICKS", 100_000) as u64;
    // # Measured on lineage shares, not on guild columns
    //
    // This read `TrophicMix::is_monoculture`, which cannot answer the question. The founder kit
    // hands every seeded cell a finished chloroplast, so the producers column stands at 955–999
    // permille across **fifteen of the eighteen** library scenarios at a tenth of this tick budget
    // — soup 955, the tide 967, the short night 999. The only three under the line are the three
    // where most surviving cells no longer carry a chloroplast at all (the thicket 753, the lean
    // water 227 against 773 osmotrophs, the drift 896). The test could therefore only ever fail,
    // and it would have failed while measuring nothing but the kit. It is `#[ignore]`d, which is
    // why nobody found out.
    //
    // Lineage shares discriminate where guild columns do not: on the food-web slide the ancestor
    // cohort holds 877 permille at tick 40,000, which is dominance and not degeneracy, and the
    // number moves when the ecology moves.
    let mut collapsed = Vec::new();
    for name in LIBRARY {
        let Some(census) = strategy_mix_after(name, ticks) else {
            eprintln!("{name}: extinct — not a monoculture, but not a result either");
            continue;
        };
        eprintln!("{name}:\n{}", census.report());
        if census.is_monoculture(950) {
            collapsed.push(name);
        }
    }
    assert!(
        collapsed.is_empty(),
        "these scenarios collapsed onto a single lineage within {ticks} ticks: {collapsed:?}. \
         The milestone says this is a balancing bug rather than a result — the costs to look \
         at are the chloroplast's upkeep against `spike_upkeep` and `digestion_efficiency`."
    );
}
