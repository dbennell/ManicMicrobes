//! Owning a kill: a spike's victim feeds the spike, and a pinned cell can be swallowed.
//!
//! Mechanism tests, under the reference economy with the two switches set explicitly — whether
//! either is on by default is the economy's business (`CLAUDE.md`, "Test groups").
//!
//! # Why
//!
//! `docs/ECONOMY.md` §19 measured what the armed lineages actually acquire by eating: almost
//! nothing. The sentinel took 492 of 518 cells on its slide while eating one `Q10` per cell-tick
//! against an upkeep of 497. Kills were not scarce — the soup logged ninety-eight thousand wounds —
//! but a spike's victim died where it stood and fed the *water*, plants included, so a weapon was
//! worth only the room it cleared. And engulfment needed twice the victim's bulk, which a grown
//! slide of cells all stuck at the same mass almost never offers.

use mm_core::cell::{CellId, CellSeed};
use mm_core::ecology::{engulf_ratio_against, EcologyConfig, CARRION};
use mm_core::fixed::{pos, q10};
use mm_core::{BiologyConfig, LightRegime, Organelle, OrganelleType, Scenario, World, Q10_ONE};

const SUGAR: usize = 8;

fn slide(kill_feeds_killer: bool) -> World {
    let mut world = World::new(Scenario {
        name: "predation".to_string(),
        seed: 7,
        width: 24,
        height: 24,
        light: LightRegime::Uniform { intensity: 0 },
        ..Scenario::reference()
    })
    .expect("world");
    let mut b = BiologyConfig::reference();
    b.ecology.kill_feeds_killer = kill_feeds_killer;
    world.set_biology(b);
    world
}

fn halting(world: &mut World) -> std::sync::Arc<mm_core::Genome> {
    world
        .genomes()
        .intern(mm_asm::assemble("HALT\n").expect("assembles").bytes)
        .expect("interned")
}

fn spawn(world: &mut World, x: i32, mass: i32, membrane: u8) -> CellId {
    let genome = halting(world);
    world.spawn_cell(CellSeed {
        x: pos(x),
        y: pos(12),
        mass,
        energy: q10(50_000),
        membrane,
        key: 11,
        badge: 0,
        species: 0,
        parent: CellId::NONE,
        birth_tick: 0,
        genome,
    })
}

/// A killer with its spike all the way out and a lysosome to digest what it gets, beside a frail
/// victim full of sugar.
fn the_pair(world: &mut World) -> (CellId, CellId) {
    let killer = spawn(world, 12, q10(60), 200);
    let victim = spawn(world, 12, q10(40), 1);
    let cells = world.cells_mut();
    let k = cells.index(killer).expect("killer");
    let mut spike = Organelle::finished(OrganelleType::Spike, 80);
    spike.control[0] = Q10_ONE as i16;
    cells.slots_mut(k)[5] = spike;
    cells.slots_mut(k)[6] = Organelle::finished(OrganelleType::Lysosome, 70);
    let v = cells.index(victim).expect("victim");
    cells.interior_mut(v)[SUGAR] = q10(30);
    world.adopt_current_contents_as_baseline();
    (killer, victim)
}

fn sugar_in_the_water(world: &World) -> i64 {
    world.substrate().total_chem()[SUGAR]
}

#[test]
fn a_spike_kill_feeds_the_killer() {
    let mut world = slide(true);
    let (killer, victim) = the_pair(&mut world);
    world.run(3);

    assert!(world.cells_mut().index(victim).is_none(), "the victim survived the spike");
    let k = world.cells_mut().index(killer).expect("the killer lived");
    let cells = world.cells();
    assert!(
        cells.interior(k)[SUGAR] > q10(20),
        "the killer got {} of the victim's 30 sugar; the kill fed somebody else",
        cells.interior(k)[SUGAR] / Q10_ONE
    );
    assert!(
        cells.interior(k)[CARRION] > 0 || cells.interior(k)[4] > 0,
        "the victim's body went nowhere near the killer"
    );
    assert!(sugar_in_the_water(&world) < i64::from(q10(10)), "the kill was spilled into the water");
    world.check_matter().expect("a kill creates and destroys nothing");
}

#[test]
fn with_it_off_the_kill_feeds_the_water() {
    let mut world = slide(false);
    let (killer, victim) = the_pair(&mut world);
    world.run(3);

    assert!(world.cells_mut().index(victim).is_none(), "the victim survived the spike");
    let k = world.cells_mut().index(killer).expect("the killer lived");
    assert_eq!(world.cells().interior(k)[SUGAR], 0, "the killer ate without being allowed to");
    assert!(sugar_in_the_water(&world) > i64::from(q10(20)), "the victim's sugar vanished");
    world.check_matter().expect("a death creates and destroys nothing");
}

#[test]
fn a_victim_is_eaten_once_however_many_spikes_land() {
    let mut world = slide(true);
    let (_, victim) = the_pair(&mut world);
    // A second killer on the other side of the same victim.
    let second = spawn(&mut world, 12, q10(60), 200);
    {
        let cells = world.cells_mut();
        let s = cells.index(second).expect("second");
        let mut spike = Organelle::finished(OrganelleType::Spike, 80);
        spike.control[0] = Q10_ONE as i16;
        cells.slots_mut(s)[5] = spike;
    }
    world.adopt_current_contents_as_baseline();
    world.run(3);
    assert!(world.cells_mut().index(victim).is_none());
    world.check_matter().expect("one victim, one meal: nothing minted by two killers");
}

#[test]
fn a_pinned_cell_needs_a_smaller_mouth_and_never_one_its_own_size() {
    let off = EcologyConfig::reference();
    let on = EcologyConfig {
        engulf_crowd_relief: Q10_ONE / 4,
        engulf_ratio_floor: Q10_ONE * 5 / 4,
        ..EcologyConfig::reference()
    };
    // At zero relief the ratio is the ratio, however crowded.
    for crowding in [None, Some(0), Some(q10(3)), Some(q10(40))] {
        assert_eq!(engulf_ratio_against(&off, crowding), off.engulf_ratio);
    }
    // A free victim costs the full ratio; a pinned one less; a very pinned one the floor.
    assert_eq!(engulf_ratio_against(&on, Some(0)), on.engulf_ratio);
    let two = engulf_ratio_against(&on, Some(q10(2)));
    assert!(two < on.engulf_ratio && two > on.engulf_ratio_floor, "{two}");
    assert_eq!(engulf_ratio_against(&on, Some(q10(40))), on.engulf_ratio_floor);
    // And no setting reaches one: nothing swallows its equal.
    let absurd = EcologyConfig {
        engulf_crowd_relief: i32::MAX,
        engulf_ratio_floor: 0,
        ..EcologyConfig::reference()
    };
    assert!(engulf_ratio_against(&absurd, Some(i32::MAX)) > Q10_ONE);
    // Nor can a floor *raise* the ratio.
    let high = EcologyConfig {
        engulf_crowd_relief: Q10_ONE,
        engulf_ratio_floor: Q10_ONE * 8,
        ..EcologyConfig::reference()
    };
    assert_eq!(engulf_ratio_against(&high, Some(q10(4))), high.engulf_ratio);
}

/// End to end: a mouth 1.75 times its victim cannot swallow it in open water, and can once the
/// victim is wedged among neighbours — with the relief on, and not without it.
#[test]
fn a_wedged_cell_is_swallowed_by_a_mouth_that_could_not_take_it_free() {
    let swallowed = |relief: bool, wedged: bool| -> bool {
        let mut world = slide(false);
        if relief {
            let mut b = world.biology().clone();
            b.ecology.engulf_crowd_relief = Q10_ONE / 4;
            b.ecology.engulf_ratio_floor = Q10_ONE * 5 / 4;
            world.set_biology(b);
        }
        let victim = spawn(&mut world, 12, q10(40), 48);
        let eater = spawn(&mut world, 12, q10(70), 48);
        {
            let cells = world.cells_mut();
            let e = cells.index(eater).expect("eater");
            let mut v = Organelle::finished(OrganelleType::Vacuole, 200);
            v.control[1] = Q10_ONE as i16;
            cells.slots_mut(e)[1] = v;
        }
        if wedged {
            for _ in 0..8 {
                spawn(&mut world, 12, q10(40), 48);
            }
        }
        world.adopt_current_contents_as_baseline();
        world.run(4);
        let gone = world.cells_mut().index(victim).is_none();
        world.check_matter().expect("books");
        gone
    };
    assert!(!swallowed(false, true), "a wedged victim was swallowed with no relief");
    assert!(!swallowed(true, false), "a free victim was swallowed by a mouth under twice its size");
    assert!(swallowed(true, true), "a wedged victim was not swallowed with the relief on");
}
