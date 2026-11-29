//! Every cell falls behind in the end, and the poor fall behind first.
//!
//! Mechanism tests under the reference economy, with `senescence` set explicitly.
//!
//! # Why
//!
//! A settled slide was a photograph. `docs/ZOO.md` §10.2 measured sixty-five deaths per million
//! cell-ticks on the soup and none at all under rival light: a cell that could pay its flat repair
//! bill lived for ever, so a slide at carrying capacity made no carrion, opened no vacancies, and
//! gave nothing to anything that eats or grows into room.

use mm_core::cell::{CellId, CellSeed};
use mm_core::fixed::{pos, q10};
use mm_core::metabolism::{senescent_wear, MetabolicRates};
use mm_core::{BiologyConfig, LightRegime, Organelle, OrganelleType, Scenario, World, Q10_ONE};

const SENESCENCE: i32 = Q10_ONE * 3;

/// `ancestor.mm` without `#divide`: it feeds and excretes like a plant and never divides, so the
/// only way it leaves is by dying.
const KEEPER: &str = "
        EXPRESS #feed
        EXPRESS #grow
        HALT
        GENE    #feed
        IMM     40
        IMM     11
        EAT
        DROP
        IMM     20
        IMM     14
        EAT
        DROP
        RET
        GENE    #grow
        IMM     255
        IMM     13
        EMIT
        DROP
        IMM     8
        IMM     8
        EMIT
        DROP
        RET
";

#[test]
fn wear_starts_at_nothing_and_grows_with_age() {
    let off = MetabolicRates::reference();
    let on = MetabolicRates {
        senescence: SENESCENCE,
        ..MetabolicRates::reference()
    };
    for age in [0, 1, 1_000, 1_000_000, u32::MAX] {
        assert_eq!(senescent_wear(&off, age), 0, "wear grew with senescence off at age {age}");
    }
    assert_eq!(senescent_wear(&on, 0), 0, "a newborn is worn");
    let mut last = 0;
    for age in (0..200_000u32).step_by(997) {
        let w = senescent_wear(&on, age);
        assert!(w >= last, "wear fell with age at {age}");
        last = w;
    }
    // Linear: at 1024 ticks, `senescence / Q10_ONE` more background wears.
    assert_eq!(senescent_wear(&on, 1024), on.background_damage * 3);
    assert!(senescent_wear(&on, u32::MAX) > 0, "wear overflowed into nothing");
}

/// A lone lit cell that cannot divide, run until it dies or `limit` ticks pass. Returns the tick
/// it died at.
fn lifespan(senescence: i32, rich: bool, limit: u64) -> Option<u64> {
    lifespan_with(senescence, 0, rich, limit)
}

fn lifespan_with(senescence: i32, max_age: u32, rich: bool, limit: u64) -> Option<u64> {
    let mut world = World::new(Scenario {
        name: "old age".to_string(),
        seed: 5,
        width: 16,
        height: 16,
        light: LightRegime::Uniform { intensity: Q10_ONE },
        ..Scenario::reference()
    })
    .expect("world");
    let mut b = BiologyConfig::reference();
    b.metabolism.rates.senescence = senescence;
    b.metabolism.rates.lifespan = max_age;
    world.set_biology(b);
    let genome = world
        .genomes()
        .intern(mm_asm::assemble(KEEPER).expect("assembles").bytes)
        .expect("interned");
    let id = world.spawn_cell(CellSeed {
        x: pos(8),
        y: pos(8),
        mass: q10(40),
        energy: q10(400),
        membrane: 24,
        key: 11,
        badge: 0,
        species: 0,
        parent: CellId::NONE,
        birth_tick: 0,
        genome,
    });
    let i = world.cells_mut().index(id).expect("spawned");
    {
        let cells = world.cells_mut();
        cells.slots_mut(i)[1] = Organelle::finished(OrganelleType::Nucleus, 40);
        cells.slots_mut(i)[2] = Organelle::finished(OrganelleType::Mitochondrion, 50);
        // The poor one gets a fraction of the rich one's light-gathering.
        let chloro = if rich { 60 } else { 12 };
        cells.slots_mut(i)[3] = Organelle::finished(OrganelleType::Chloroplast, chloro);
        cells.interior_mut(i)[11] = q10(400);
        cells.interior_mut(i)[14] = q10(100);
    }
    world.adopt_current_contents_as_baseline();
    let mut t = 0;
    while t < limit {
        world.run(100);
        t += 100;
        if world.cells_mut().index(id).is_none() {
            world.check_matter().expect("a death of old age creates and destroys nothing");
            return Some(t);
        }
    }
    None
}

#[test]
fn an_earning_cell_lives_for_ever_without_it_and_not_with_it() {
    assert_eq!(lifespan(0, true, 20_000), None, "a well-fed cell died with senescence off");
    let died = lifespan(SENESCENCE, true, 20_000);
    assert!(died.is_some(), "a cell that never divides outlived 20,000 ticks with senescence on");
}

#[test]
fn the_poor_fall_behind_first() {
    let rich = lifespan(SENESCENCE, true, 40_000).expect("the rich cell died");
    let poor = lifespan(SENESCENCE, false, 40_000).expect("the poor cell died");
    eprintln!("at senescence {SENESCENCE}: rich {rich} ticks, poor {poor} ticks");
    assert!(
        poor < rich,
        "a cell earning a fifth as much lived {poor} ticks against the rich one's {rich}; \
         lifespan should follow earnings"
    );
}

#[test]
fn a_lifespan_ends_the_rich_and_the_poor_alike() {
    // No senescence at all: only the lifespan can end these cells, and it ends both at it.
    let rich = lifespan_with(0, 5_000, true, 20_000).expect("the rich cell outlived its lifespan");
    let poor = lifespan_with(0, 5_000, false, 20_000).expect("the poor cell outlived its lifespan");
    assert!((5_000..=5_100).contains(&rich), "the rich cell died at {rich}");
    assert!((5_000..=5_100).contains(&poor), "the poor cell died at {poor}");
    // And off, nothing changes.
    assert_eq!(lifespan_with(0, 0, true, 20_000), None);
}
