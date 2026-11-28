//! Why nothing lives without light: a probe. Report group — every test ignored, run on purpose.
//!
//! `tests/goals.rs::acceptance_something_lives_by_eating` failed on every seed of both economies:
//! not one lineage, in 160 bouts, mostly without a chloroplast and mostly with a stomach or a
//! spike. This follows the two candidates through time, against the latest economy, with the
//! slide's ecology counters beside them, to say where each one fails.
//!
//! ```text
//! cargo test --release -p mm-core --test heterotroph_probe -- --ignored --nocapture
//! MM_WORLD=soup MM_TICKS=40000 ...
//! ```

use mm_core::ruleset::RulesetLibrary;
use mm_core::{Placement, Scenario, World};

fn root(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

fn source(genome: &str) -> String {
    std::fs::read_to_string(root("genomes").join(genome)).expect("genome")
}

fn asm(text: &str) -> Vec<u8> {
    mm_asm::assemble(text).expect("assemble").bytes
}

/// `engulfer.mm` with its chloroplast build taken out: a pure predator.
fn devourer() -> String {
    let src = source("engulfer.mm");
    let cut = "        IMM     100             ; chloroplast — the only income this cell has\n        IMM     3\n        IMM     3\n        BUILD\n";
    assert!(src.contains(cut), "engulfer.mm's chloroplast build moved");
    src.replace(cut, "")
}

/// `sentinel.mm` with its chloroplast build taken out: a hunter that lives by what it kills.
///
/// `how_a_stabber_dies` found it eating its own children — of 677 born on `predator_introduction`,
/// 644 were killed and eaten by their own kind, because a spike hits everything in reach and a
/// mother between a stranger and her daughter arms on the stranger. A kin guard was tried (a touch
/// reading counting how many in reach dress like the nearest, which would have been ISA 17) and
/// traded the cannibalism for starvation: the spike stays out between decisions so daughters born
/// in that window were still struck, and a mother with a daughter beside her — in a jam, for ever —
/// never drew again. A sessile spike cannot live beside its own offspring, whatever it can sense.
fn stabber() -> String {
    let src = source("sentinel.mm");
    let cut = "        IMM     55\n        IMM     3               ; chloroplast\n        IMM     3\n        BUILD\n";
    assert!(src.contains(cut), "sentinel.mm's chloroplast build moved");
    src.replace(cut, "")
}

fn world(name: &str, seed: u64) -> World {
    let mut lib = RulesetLibrary::new();
    for entry in std::fs::read_dir(root("rulesets")).expect("rulesets") {
        let path = entry.expect("entry").path();
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
        lib.insert(&stem, &std::fs::read_to_string(&path).expect("r")).expect("parses");
    }
    let text = std::fs::read_to_string(root("scenarios").join(format!("{name}.ron"))).expect("w");
    let mut s = lib.load_scenario(&text).expect("loads");
    // `MM_SET=path=value,path=value`: try a rule without writing a ruleset for it.
    if let Ok(set) = std::env::var("MM_SET") {
        let mut rules = mm_core::ruleset::Rules::of(&s);
        for kv in set.split(',').filter(|kv| !kv.is_empty()) {
            let (path, value) = kv.split_once('=').expect("path=value");
            let value = match value {
                "true" => mm_core::params::Value::Bool(true),
                "false" => mm_core::params::Value::Bool(false),
                n => mm_core::params::Value::Int(n.parse().expect("a number")),
            };
            rules = mm_core::params::set(&rules, path, value).expect("a parameter");
        }
        rules.apply_to(&mut s);
    }
    World::new(Scenario { seed, ..s }).expect("world")
}

#[test]
#[ignore = "probe: run on purpose"]
fn where_the_heterotrophs_fail() {
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(30_000);
    let only = std::env::var("MM_WORLD").ok();
    let worlds = ["soup", "the_lean_water", "the_shallows", "predator_introduction"];
    let (ancestor, ghoul, devour, engulf, stab) = (
        asm(&source("ancestor.mm")),
        asm(&source("ghoul.mm")),
        asm(&devourer()),
        asm(&source("engulfer.mm")),
        asm(&stabber()),
    );
    for name in worlds.iter().filter(|w| only.as_deref().is_none_or(|o| o == **w)) {
        let mut w = world(name, 0x5EED);
        // `MM_LATE`: the producers first, and the eaters introduced once there is something to
        // eat — the way a species is put on a living slide.
        let late: u64 = std::env::var("MM_LATE").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
        let mut cohorts = w.place_community(&[("auto", &ancestor, 24)], Placement::Spread);
        if late > 0 {
            w.run(late);
        }
        cohorts.extend(w.place_community(
            &[("ghoul", &ghoul, 8), ("devour", &devour, 8), ("engulf", &engulf, 8), ("stab", &stab, 8)],
            Placement::Spread,
        ));
        println!("\n== {name}");
        let (mut eaten, mut digested, mut scavenged) = (0u64, 0i64, 0i64);
        let step = ticks / 15;
        for k in 1..=15 {
            for _ in 0..step {
                w.run(1);
                let r = w.report();
                eaten += u64::from(r.ecology.engulfed) + u64::from(r.ecology.captured);
                digested += r.ecology.digested;
                scavenged += r.ecology.scavenged;
            }
            let c = w.census(&cohorts);
            let cells = |l: &str| c.cohort(l).map_or(0, |r| r.cells);
            let mass = |l: &str| {
                let n = cells(l).max(1);
                let total: i64 = w
                    .cells()
                    .iter()
                    .filter(|i| {
                        c.cohorts
                            .iter()
                            .find(|r| r.label == l)
                            .is_some_and(|r| mm_core::census::root_of(w.archive(), w.cells().species[*i]) == r.root)
                    })
                    .map(|i| i64::from(w.cells().mass[i] / mm_core::Q10_ONE))
                    .sum();
                total / i64::from(n)
            };
            println!(
                "t={:>6} total {:>5} | auto {:>4} | ghoul {:>4} | devour {:>4} (mass {:>3}) | engulf {:>4} (mass {:>3}) | stab {:>4} | eaten {eaten} digested {} scavenged {}",
                k * step,
                c.total,
                cells("auto"),
                cells("ghoul"),
                cells("devour"),
                mass("devour"),
                cells("engulf"),
                mass("engulf"),
                cells("stab"),
                digested / i64::from(mm_core::Q10_ONE),
                scavenged / i64::from(mm_core::Q10_ONE),
            );
        }
    }
}

/// The stabber alone, introduced into a settled slide: where it persists, and what holds it back.
#[test]
#[ignore = "probe: run on purpose"]
fn where_a_stabber_persists() {
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(40_000);
    let late: u64 = std::env::var("MM_LATE").ok().and_then(|s| s.parse().ok()).unwrap_or(8_000);
    let (ancestor, stab) = (asm(&source("ancestor.mm")), asm(&stabber()));
    for name in ["soup", "the_lean_water", "the_shallows", "predator_introduction", "the_open_water", "the_thicket"] {
        for seed in [0x5EED_u64, 0xBEEF] {
            let mut w = world(name, seed);
            let mut cohorts = w.place_community(&[("auto", &ancestor, 24)], Placement::Spread);
            w.run(late);
            cohorts.extend(w.place_community(&[("stab", &stab, 8)], Placement::Spread));
            let (mut eaten, mut wedged, mut poor, mut births) = (0u64, 0u64, 0u64, 0u64);
            let mut trace = Vec::new();
            for t in 0..(ticks - late) {
                w.run(1);
                let r = w.report();
                eaten += u64::from(r.ecology.captured) + u64::from(r.ecology.engulfed);
                wedged += u64::from(r.biology.split_wedged);
                poor += u64::from(r.biology.split_no_energy);
                births += u64::from(r.biology.births);
                if t % 4_000 == 0 {
                    let c = w.census(&cohorts);
                    trace.push(c.cohort("stab").map_or(0, |r| r.cells));
                }
            }
            let c = w.census(&cohorts);
            let stab_cells = c.cohort("stab").map_or(0, |r| r.cells);
            let energy: Vec<i32> = w
                .cells()
                .iter()
                .filter(|i| {
                    c.cohorts.iter().find(|r| r.label == "stab").is_some_and(|r| {
                        mm_core::census::root_of(w.archive(), w.cells().species[*i]) == r.root
                    })
                })
                .map(|i| w.cells().energy[i] / mm_core::Q10_ONE)
                .collect();
            println!(
                "{name:<22} {seed:#06x}: stab {stab_cells:>4} of {:>5} (trace {trace:?}) | eaten {eaten} | \
                 slide births {births}, refused wedged {wedged}, poor {poor} | stab energy {energy:?}",
                c.total
            );
        }
    }
}

/// How a stabber dies: who struck it, and what it had when it went.
#[test]
#[ignore = "probe: run on purpose"]
fn how_a_stabber_dies() {
    use std::collections::BTreeMap;
    let name = std::env::var("MM_WORLD").unwrap_or_else(|_| "predator_introduction".into());
    let (ancestor, stab) = (asm(&source("ancestor.mm")), asm(&stabber()));
    let mut w = world(&name, 0x5EED);
    let mut cohorts = w.place_community(&[("auto", &ancestor, 24)], Placement::Spread);
    w.run(8_000);
    cohorts.extend(w.place_community(&[("stab", &stab, 8)], Placement::Spread));
    let root = cohorts.last().map(|c| c.root).expect("cohort");
    let is_stab = |w: &World, i: usize| mm_core::census::root_of(w.archive(), w.cells().species[i]) == root;
    // id -> (energy, damage, tolerance)
    let mut last: BTreeMap<mm_core::CellId, (i32, i32, i32)> = BTreeMap::new();
    let (mut by_kin, mut by_other, mut eaten_by_kin, mut starved, mut worn, mut born) = (0, 0, 0, 0, 0, 0);
    for _ in 0..30_000 {
        w.run(1);
        let mut struck_by: BTreeMap<mm_core::CellId, bool> = BTreeMap::new();
        for d in w.deeds() {
            let actor_stab = w.cells().index(d.actor).is_some_and(|i| is_stab(&w, i));
            if last.contains_key(&d.target) {
                match d.kind {
                    mm_core::ecology::DeedKind::Struck { .. } => {
                        struck_by.insert(d.target, actor_stab);
                    }
                    mm_core::ecology::DeedKind::Swallowed if actor_stab => eaten_by_kin += 1,
                    _ => {}
                }
            }
        }
        let mut now: BTreeMap<mm_core::CellId, (i32, i32, i32)> = BTreeMap::new();
        for i in w.cells().iter().filter(|i| is_stab(&w, *i)) {
            let tol = mm_core::fixed::q10(i32::from(w.cells().slots(i)[0].param));
            now.insert(w.cells().id_at(i), (w.cells().energy[i], w.cells().damage[i], tol));
        }
        born += now.keys().filter(|id| !last.contains_key(id)).count();
        for (id, (energy, damage, tol)) in &last {
            if now.contains_key(id) {
                continue;
            }
            match struck_by.get(id) {
                Some(true) => by_kin += 1,
                Some(false) => by_other += 1,
                None if *energy < mm_core::fixed::q10(30) => starved += 1,
                None => {
                    worn += 1;
                    if worn <= 5 {
                        println!("  died unstruck: energy {} damage {}/{}", energy / 1024, damage / 1024, tol / 1024);
                    }
                }
            }
        }
        last = now;
    }
    println!(
        "{name}: {born} stabbers seen, {} alive at the end. Deaths: struck by kin {by_kin}, struck by \
         others {by_other}, starved {starved}, unstruck and fed {worn}. Kin eaten by kin: {eaten_by_kin}",
        last.len()
    );
}

/// What a lineage "mostly without a chloroplast" actually is, on the worlds where the goals found
/// one: plants caught mid-build, or cells living without light.
#[test]
#[ignore = "probe: run on purpose"]
fn what_the_pale_lineages_are() {
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(60_000);
    let archetypes = [
        ("auto", "ancestor.mm"),
        ("scav", "scavenger.mm"),
        ("hunt", "sentinel.mm"),
        ("filt", "sponge.mm"),
        ("engulf", "engulfer.mm"),
        ("ghoul", "ghoul.mm"),
        ("stalk", "stalker.mm"),
    ];
    let bytes: Vec<(&str, Vec<u8>)> = archetypes.iter().map(|(l, g)| (*l, asm(&source(g)))).collect();
    for (name, seed) in [("the_thicket", 0x60A1_u64), ("the_lean_water", 0x60A1), ("the_lean_water", 0x60A2)] {
        let mut w = world(name, seed);
        let members: Vec<(&str, &[u8], u32)> = bytes.iter().map(|(l, b)| (*l, b.as_slice(), 8u32)).collect();
        let cohorts = w.place_community(&members, Placement::Spread);
        w.run(ticks);
        let census = w.census(&cohorts);
        println!("\\n== {name} {seed:#06x}: {} cells", census.total);
        for c in &census.cohorts {
            if c.cells * 20 < census.total {
                continue;
            }
            let mine: Vec<usize> = w
                .cells()
                .iter()
                .filter(|i| mm_core::census::root_of(w.archive(), w.cells().species[*i]) == c.root)
                .collect();
            let (mut active, mut inactive, mut none, mut mito) = (0, 0, 0, 0);
            let mut pale_age: Vec<u32> = Vec::new();
            let mut pale_energy: Vec<i32> = Vec::new();
            for &i in &mine {
                let slots = w.cells().slots(i);
                let chl: Vec<_> = slots.iter().filter(|o| o.kind == mm_core::OrganelleType::Chloroplast && o.is_present()).collect();
                mito += usize::from(slots.iter().any(|o| o.kind == mm_core::OrganelleType::Mitochondrion && o.is_active()));
                if chl.iter().any(|o| o.is_active()) {
                    active += 1;
                } else if !chl.is_empty() {
                    inactive += 1;
                } else {
                    none += 1;
                    pale_age.push(w.cells().age[i]);
                    pale_energy.push(w.cells().energy[i] / mm_core::Q10_ONE);
                }
            }
            pale_age.sort_unstable();
            pale_energy.sort_unstable();
            let med = |v: &Vec<u32>| v.get(v.len() / 2).copied().unwrap_or(0);
            let mede = |v: &Vec<i32>| v.get(v.len() / 2).copied().unwrap_or(0);
            println!(
                "  {:<7} {:>5} cells: chloroplast active {active}, present but not active {inactive}, none {none}; \\
                 mitochondrion {mito}. Chloroplast-free cells: median age {}, median energy {}",
                c.label,
                mine.len(),
                med(&pale_age),
                mede(&pale_energy)
            );
        }
    }
}

/// Whether `osmotroph.mm` — no chloroplast, eats the sugar plants excrete — makes a living, counted
/// by *working* heterotrophs: an active mitochondrion and no active chloroplast, so that a hulk
/// with neither cannot flatter it.
#[test]
#[ignore = "probe: run on purpose"]
fn does_an_osmotroph_live() {
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(40_000);
    let (ancestor, osmo) = (asm(&source("ancestor.mm")), asm(&source("osmotroph.mm")));
    let only = std::env::var("MM_WORLD").ok();
    let worlds = ["soup", "the_lean_water", "the_thicket", "the_shallows", "predator_introduction", "the_estuary"];
    for name in worlds.iter().filter(|w| only.as_deref().is_none_or(|o| o == **w)) {
        let name = *name;
        let mut w = world(name, 0x60A1);
        let cohorts = w.place_community(&[("auto", &ancestor, 24), ("osmo", &osmo, 8)], Placement::Spread);
        let mut trace = Vec::new();
        for _ in 0..8 {
            w.run(ticks / 8);
            let c = w.census(&cohorts);
            let root = c.cohort("osmo").map(|r| r.root);
            let working = w
                .cells()
                .iter()
                .filter(|i| root.is_some_and(|r| mm_core::census::root_of(w.archive(), w.cells().species[*i]) == r))
                .filter(|i| {
                    let s = w.cells().slots(*i);
                    s.iter().any(|o| o.kind == mm_core::OrganelleType::Mitochondrion && o.is_active())
                        && !s.iter().any(|o| o.kind == mm_core::OrganelleType::Chloroplast && o.is_active())
                })
                .count();
            trace.push((c.cohort("osmo").map_or(0, |r| r.cells), working, c.total));
            // `MM_WHERE`: osmotrophs and dissolved sugar by vertical band of eight squares.
            if std::env::var("MM_WHERE").is_ok() {
                let width = w.substrate().width() as i32;
                let height = w.substrate().height() as i32;
                let bands = (width / 8).max(1);
                let mut cells_in = vec![0u32; bands as usize];
                for i in w.cells().iter() {
                    if root.is_some_and(|r| mm_core::census::root_of(w.archive(), w.cells().species[i]) == r) {
                        let x = mm_core::fixed::pos_to_square(w.cells().x[i]).clamp(0, width - 1);
                        cells_in[(x / 8) as usize] += 1;
                    }
                }
                let sugar: Vec<i64> = (0..bands)
                    .map(|b| {
                        let mut t = 0i64;
                        for x in b * 8..(b * 8 + 8).min(width) {
                            for y in 0..height {
                                t += i64::from(w.substrate().chem_at(8, x, y));
                            }
                        }
                        t / i64::from(8 * height) / 1024
                    })
                    .collect();
                println!("    osmo by band {cells_in:?}  sugar/square by band {sugar:?}");
                let mut inside: Vec<(i32, i32, i32, i32, i32)> = w
                    .cells()
                    .iter()
                    .filter(|i| root.is_some_and(|r| mm_core::census::root_of(w.archive(), w.cells().species[*i]) == r))
                    .map(|i| {
                        let c = w.cells();
                        let solute: i32 = c.interior(i).iter().map(|v| v / 1024).sum();
                        (c.interior(i)[8] / 1024, solute, c.energy[i] / 1024, c.damage[i] / 1024, c.mass[i] / 1024)
                    })
                    .collect();
                inside.sort_unstable();
                if let Some(m) = inside.get(inside.len() / 2) {
                    println!("    median osmo: sugar {} solute {} energy {} damage {} mass {}", m.0, m.1, m.2, m.3, m.4);
                }
            }
        }
        println!("{name:<22} osmo (cells, working heterotrophs, slide): {trace:?}");
    }
}

/// The devourer — `engulfer.mm` without a chloroplast — introduced into a settled slide as an
/// *adult*, at `MM_ADULT` mass (default 150), to separate "cannot make a living" from "was seeded
/// too small to swallow anything and has no light to grow on".
#[test]
#[ignore = "probe: run on purpose"]
fn does_an_adult_devourer_live() {
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(40_000);
    let adult: i32 = std::env::var("MM_ADULT").ok().and_then(|s| s.parse().ok()).unwrap_or(150);
    let (ancestor, devour) = (asm(&source("ancestor.mm")), asm(&devourer()));
    for name in ["soup", "the_shallows", "predator_introduction", "the_open_water", "the_thicket"] {
        let mut w = world(name, 0x60A1);
        let mut cohorts = w.place_community(&[("auto", &ancestor, 24)], Placement::Spread);
        w.run(8_000);
        let placed = w.place_community(&[("devour", &devour, 8)], Placement::Spread);
        let root = placed[0].root;
        for i in w.cells().iter().collect::<Vec<_>>() {
            if mm_core::census::root_of(w.archive(), w.cells().species[i]) == root {
                w.cells_mut().mass[i] = mm_core::fixed::q10(adult);
                // The wall an adult engulfer builds for itself: a founder's membrane is not
                // made to hold an adult's mass.
                w.cells_mut().slots_mut(i)[0].param = 200;
                // `MM_BUILT`: the rest of the body already built — the vacuole that is its mouth
                // and the lysosome that digests — and a full tank, so the question is only
                // whether a working predator makes a living, not whether it can get started.
                if std::env::var("MM_BUILT").is_ok() {
                    use mm_core::{Organelle, OrganelleType};
                    w.cells_mut().slots_mut(i)[4] = Organelle::finished(OrganelleType::Vacuole, 120);
                    w.cells_mut().slots_mut(i)[6] = Organelle::finished(OrganelleType::Lysosome, 100);
                    w.cells_mut().energy[i] = mm_core::fixed::q10(3_000);
                }
            }
        }
        w.adopt_current_contents_as_baseline();
        let count = |w: &World| {
            w.cells().iter().filter(|i| mm_core::census::root_of(w.archive(), w.cells().species[*i]) == root).count()
        };
        let at_placing = count(&w);
        w.run(50);
        println!("{name:<22} placed {at_placing}, alive after 50 ticks {}", count(&w));
        cohorts.extend(placed);
        let mut trace = Vec::new();
        let mut eaten = 0u64;
        for _ in 0..8 {
            for _ in 0..(ticks - 8_000) / 8 {
                w.run(1);
                eaten += u64::from(w.report().ecology.engulfed);
            }
            let c = w.census(&cohorts);
            trace.push(c.cohort("devour").map_or(0, |r| r.cells));
        }
        println!("{name:<22} adult devourers: {trace:?}, eaten {eaten}");
    }
}

/// How an osmotroph dies in the estuary: what it had in its last tick.
#[test]
#[ignore = "probe: run on purpose"]
fn how_an_osmotroph_dies() {
    use std::collections::BTreeMap;
    let (ancestor, osmo) = (asm(&source("ancestor.mm")), asm(&source("osmotroph.mm")));
    let mut w = world("the_estuary", 0x60A1);
    let cohorts = w.place_community(&[("auto", &ancestor, 24), ("osmo", &osmo, 8)], Placement::Spread);
    let root = cohorts[1].root;
    let mine = |w: &World, i: usize| mm_core::census::root_of(w.archive(), w.cells().species[i]) == root;
    // id -> (energy, damage, tolerance, mass, age, sugar, x)
    let mut last: BTreeMap<mm_core::CellId, (i32, i32, i32, i32, u32, i32, i32)> = BTreeMap::new();
    let mut deaths: Vec<(i32, i32, i32, i32, u32, i32, i32)> = Vec::new();
    let mut born = 0usize;
    let span: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(20_000);
    for _ in 0..span {
        w.run(1);
        let mut now = BTreeMap::new();
        for i in w.cells().iter().filter(|i| mine(&w, *i)) {
            let c = w.cells();
            let tol = mm_core::fixed::q10(i32::from(c.slots(i)[0].param));
            let x = mm_core::fixed::pos_to_square(c.x[i]);
            now.insert(c.id_at(i), (c.energy[i] / 1024, c.damage[i] / 1024, tol / 1024, c.mass[i] / 1024, c.age[i], c.interior(i)[8] / 1024, x));
        }
        born += now.keys().filter(|id| !last.contains_key(id)).count();
        deaths.extend(last.iter().filter(|(id, _)| !now.contains_key(id)).map(|(_, v)| *v));
        last = now;
    }
    println!("osmotrophs: {born} seen, {} died, {} alive", deaths.len(), last.len());
    let starved = deaths.iter().filter(|d| d.0 < 30).count();
    let broken = deaths.iter().filter(|d| d.1 * 10 >= d.2 * 9).count();
    let tiny = deaths.iter().filter(|d| d.3 < 8).count();
    println!("  starved (energy < 30) {starved}, membrane near tolerance {broken}, mass under 8 {tiny}");
    let mut by_band = [0u32; 8];
    for d in &deaths {
        by_band[(d.6.clamp(0, 63) / 8) as usize] += 1;
    }
    println!("  deaths by band of eight squares, river on the left: {by_band:?}");
    let mut alive_band = [0u32; 8];
    for v in last.values() {
        alive_band[(v.6.clamp(0, 63) / 8) as usize] += 1;
    }
    println!("  alive by band: {alive_band:?}");
    for d in deaths.iter().filter(|d| d.6 < 16).take(8) {
        println!("  died near the river: energy {} damage {}/{} mass {} age {} sugar {} x {}", d.0, d.1, d.2, d.3, d.4, d.5, d.6);
    }
}

/// One newborn osmotroph, followed from birth: where its energy goes.
#[test]
#[ignore = "probe: run on purpose"]
fn one_newborn_osmotroph() {
    let (ancestor, osmo) = (asm(&source("ancestor.mm")), asm(&source("osmotroph.mm")));
    let mut w = world("the_estuary", 0x60A1);
    let cohorts = w.place_community(&[("auto", &ancestor, 24), ("osmo", &osmo, 8)], Placement::Spread);
    let root = cohorts[1].root;
    let mut seen = std::collections::BTreeSet::new();
    for i in w.cells().iter() {
        seen.insert(w.cells().id_at(i));
    }
    let mut followed = 0;
    for _ in 0..20_000 {
        w.run(1);
        let newborn = w.cells().iter().find(|i| {
            !seen.contains(&w.cells().id_at(*i))
                && mm_core::census::root_of(w.archive(), w.cells().species[*i]) == root
        });
        for i in w.cells().iter() {
            seen.insert(w.cells().id_at(i));
        }
        let Some(i) = newborn else { continue };
        let id = w.cells().id_at(i);
        println!("newborn at t={}", w.tick_count());
        for t in 0..120 {
            let Some(i) = w.cells_mut().index(id) else {
                println!("  died at age {t}");
                break;
            };
            if t % 6 == 0 {
                let c = w.cells();
                let organs: Vec<String> = c
                    .slots(i)
                    .iter()
                    .filter(|o| o.is_present())
                    .map(|o| format!("{}{}", o.kind.name(), if o.is_active() { "" } else { "(building)" }))
                    .collect();
                let solute: i32 = c.interior(i).iter().map(|v| v / 1024).sum();
                println!(
                    "  age {t:>3}: energy {:>4} mass {:>4} solute {:>4} sugar {:>3} carbon {:>3} | {}",
                    c.energy[i] / 1024,
                    c.mass[i] / 1024,
                    solute,
                    c.interior(i)[8] / 1024,
                    c.interior(i)[4] / 1024,
                    organs.join(" ")
                );
            }
            w.run(1);
        }
        followed += 1;
        if followed >= 2 {
            break;
        }
    }
}
