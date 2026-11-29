//! A plant is limited by its light, and a founder is what its genome makes it.
//!
//! Mechanism tests under the reference economy, with the two settings named explicitly.
//!
//! # Why
//!
//! `docs/ECONOMY.md` §1: every shipped genome fixed more than it could burn — a param-60
//! chloroplast beside a param-50 mitochondrion, at one shared rate — so a lit cell's income was
//! capped by its mitochondrion, light never bound, and food could only ever be redundant to a cell
//! that photosynthesised. And `World::place_founders` handed every founder a chloroplast whatever
//! its genome said, so every lineage on every slide started as a plant.

use mm_core::cell::{CellId, CellSeed};
use mm_core::fixed::{pos, q10};
use mm_core::{
    BiologyConfig, LightRegime, Organelle, OrganelleType, Placement, Scenario, World, Q10_ONE,
};

const SUGAR: usize = 8;
const WASTE: usize = 11;
const OXIDANT: usize = 14;

/// A lone lit cell with a param-60 chloroplast and a param-50 mitochondrion — the library's
/// standard body — run for `ticks`, with `food` units of sugar already inside it. Returns the
/// energy it gained.
fn income(photosynthesis_per_param: i32, food: i32, ticks: u64) -> i32 {
    income_of(photosynthesis_per_param, food, ticks, 40, 0)
}

/// The same lone cell at `mass`, with `light_per_area` set.
fn income_of(photosynthesis_per_param: i32, food: i32, ticks: u64, mass: i32, light_per_area: i32) -> i32 {
    let mut world = World::new(Scenario {
        name: "lit".to_string(),
        seed: 3,
        width: 16,
        height: 16,
        light: LightRegime::Uniform { intensity: Q10_ONE },
        ..Scenario::reference()
    })
    .expect("world");
    let mut b = BiologyConfig::reference();
    b.metabolism.rates.photosynthesis_per_param = photosynthesis_per_param;
    b.metabolism.rates.light_per_area = light_per_area;
    // Nothing but conversion moving the energy: no bank leak to hide a difference in.
    b.metabolism.rates.energy_leak = 0;
    world.set_biology(b);
    let genome = world
        .genomes()
        .intern(mm_asm::assemble("HALT\n").expect("assembles").bytes)
        .expect("interned");
    let id = world.spawn_cell(CellSeed {
        x: pos(8),
        y: pos(8),
        mass: q10(mass),
        energy: q10(100),
        membrane: 48,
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
        cells.slots_mut(i)[2] = Organelle::finished(OrganelleType::Mitochondrion, 50);
        cells.slots_mut(i)[3] = Organelle::finished(OrganelleType::Chloroplast, 60);
        cells.interior_mut(i)[WASTE] = q10(200);
        cells.interior_mut(i)[OXIDANT] = q10(200);
        cells.interior_mut(i)[SUGAR] = q10(food);
    }
    world.adopt_current_contents_as_baseline();
    let before = world.cells().energy[i];
    world.run(ticks);
    let i = world.cells_mut().index(id).expect("alive");
    world.cells().energy[i] - before
}

#[test]
fn a_saturated_plant_gains_nothing_from_food() {
    // The reference economy's own rate: the chloroplast out-supplies the mitochondrion, so the
    // mitochondrion is the cap and a meal is redundant.
    let rate = BiologyConfig::reference().metabolism.rates.photosynthesis_per_param;
    let fasting = income(rate, 0, 20);
    let fed = income(rate, 40, 20);
    // Food buys it nothing — if anything a little less, because sugar it cannot burn is solute
    // it pays turgor on.
    assert!(
        fed <= fasting + fasting / 50,
        "a saturated plant earned {fed} fed against {fasting} fasting; food should buy it nothing"
    );
}

#[test]
fn a_light_limited_plant_earns_more_when_it_eats() {
    let rate = BiologyConfig::reference().metabolism.rates.photosynthesis_per_param / 2;
    let fasting = income(rate, 0, 20);
    let fed = income(rate, 40, 20);
    assert!(
        fed > fasting + fasting / 5,
        "with photosynthesis below the mitochondrion's rate, a fed plant earned {fed} against \
         {fasting} fasting — the spare capacity was not filled by food"
    );
    // And the light still pays: a light-limited plant is a poorer plant, not a dead one.
    assert!(fasting > 0, "a light-limited plant earned nothing from its light: {fasting}");
    let saturated = income(rate * 2, 0, 20);
    assert!(fasting < saturated, "halving the rate did not halve anything: {fasting} vs {saturated}");
}

#[test]
fn a_founder_is_handed_the_chloroplast_the_economy_says_and_no_other() {
    for (kit, expect) in [(60u8, true), (0u8, false)] {
        let mut world = World::new(Scenario {
            name: "kit".to_string(),
            width: 32,
            height: 32,
            ..Scenario::reference()
        })
        .expect("world");
        let mut b = BiologyConfig::reference();
        b.founder_chloroplast = kit;
        world.set_biology(b);
        let bytes = mm_asm::assemble("HALT\n").expect("assembles").bytes;
        world.place_community(&[("x", &bytes, 4)], Placement::Spread);
        for i in world.cells().iter() {
            let has = world
                .cells()
                .slots(i)
                .iter()
                .any(|o| o.kind == OrganelleType::Chloroplast && o.is_present());
            assert_eq!(has, expect, "kit {kit}: a founder's chloroplast is {has}");
            let mito = world
                .cells()
                .slots(i)
                .iter()
                .any(|o| o.kind == OrganelleType::Mitochondrion);
            assert!(mito, "a founder was not given a mitochondrion");
        }
    }
}

#[test]
fn a_plant_is_limited_by_the_light_that_falls_on_its_area() {
    let rate = BiologyConfig::reference().metabolism.rates.photosynthesis_per_param;
    // Off: a chloroplast fixes what its size says, whatever the cell around it.
    let (small, large) = (income_of(rate, 0, 20, 30, 0), income_of(rate, 0, 20, 120, 0));
    assert!((small - large).abs() * 20 < large.max(1), "size mattered with the bound off: {small} vs {large}");
    // On: the same chloroplast in a small cell catches only what its face admits.
    let (small, large) = (income_of(rate, 0, 20, 30, 480), income_of(rate, 0, 20, 120, 480));
    assert!(small * 10 < large * 9, "a small cell fixed {small} against a large one's {large}");
    assert!(small > 0, "a small cell fixed nothing at all");
}
