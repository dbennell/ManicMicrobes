//! A slide where phosphorus is a *place* rather than a level.
//!
//! `crates/mm-core/src/chem.rs` describes the world this is trying to build, and no scenario has
//! ever built it:
//!
//! > Phosphorus does not move at all. Its cycle has no gas phase — the only primary source is
//! > rock — which is why it is so often the ultimate limiting nutrient, and here it means **an
//! > outcrop is a *location* rather than a level**.
//!
//! All twenty shipped worlds seed it `Uniform`. Measured, that makes it a per-square coin toss
//! rather than a scarcity: a nucleus costs 67 `Q10` of phosphorus, a square at the shipped 4,096
//! holds sixty-one nuclei's worth, and because nothing carries phosphate but a cell that ate it,
//! a cell draws only on its own square and its own interior. So the slide flips between "every
//! square can raise a nucleus" and "none can" inside one factor-of-four step — 4,096 and 409
//! return byte-identical populations, and 64 collapses them (`tests/phosphorus_governor.rs`).
//!
//! Concentrating the same phosphorus into outcrops should turn that step into a geography:
//! ground that can raise a nucleus and ground that cannot, with the barren majority reachable
//! only by a cell carrying its own supply — or by one that takes another cell's. Engulfment
//! already hands over a victim's minerals whole and untaxed (`ecology.rs`, "You get what it
//! had"), and a cell that dies uneaten drops its phosphorus exactly where it fell and it never
//! spreads. So on barren ground the only phosphorus in the world is inside other cells, which is
//! the first structural reason predation would pay in this project.
//!
//! This measures whether that is true before anything is written into `scenarios/`.
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test outcrop_world -- --ignored --nocapture
//! ```

use mm_core::fixed::Q10_ONE;
use mm_core::scenario::Seeding;
use mm_core::{Placement, Scenario, World};

fn root(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

fn asm(genome: &str) -> Vec<u8> {
    let source = std::fs::read_to_string(root(genome)).expect("genome");
    mm_asm::assemble(&source).expect("assemble").bytes
}

const PHOSPHORUS: usize = 6;

/// One candidate world: how the same element is laid out.
struct Layout {
    label: String,
    /// `n x n` outcrops evenly spaced. Zero means seed it uniformly instead.
    grid: u32,
    /// Side of each outcrop, in squares.
    size: u32,
    per_square: i32,
}

/// The world with its phosphorus rearranged, and nothing else touched.
fn world_with(layout: &Layout) -> Scenario {
    let text =
        std::fs::read_to_string(root("scenarios/predator_introduction.ron")).expect("scenario");
    let mut scenario = Scenario::from_ron(&text).expect("parse");
    scenario.seeding.retain(|s| !matches!(s, Seeding::Uniform { chemical, .. } if *chemical == PHOSPHORUS));
    if layout.grid == 0 {
        scenario.seeding.push(Seeding::Uniform {
            chemical: PHOSPHORUS,
            per_square: layout.per_square,
        });
        return scenario;
    }
    // Evenly spaced so that no part of the slide is more than half a spacing from a deposit —
    // the question is whether *distance* to phosphorus matters, which needs somewhere to be
    // far from without being unreachable.
    let step = scenario.width / layout.grid;
    for gy in 0..layout.grid {
        for gx in 0..layout.grid {
            scenario.seeding.push(Seeding::Patch {
                chemical: PHOSPHORUS,
                x: gx * step + step / 2 - layout.size / 2,
                y: gy * step + step / 2 - layout.size / 2,
                width: layout.size,
                height: layout.size,
                per_square: layout.per_square,
            });
        }
    }
    scenario
}

fn area_percent(world: &World) -> u32 {
    let mut area = 0f64;
    for i in world.cells().iter() {
        let r = f64::from(mm_core::biology::radius(world.cells(), i)) / f64::from(Q10_ONE);
        area += std::f64::consts::PI * r * r;
    }
    let slide = f64::from(world.scenario().width) * f64::from(world.scenario().height);
    ((area / slide) * 100.0) as u32
}

/// Cells carrying a nucleus. The ones that can still reproduce, and — since the nucleus is the
/// only thing phosphorus buys — the only ones worth eating for it.
fn nucleated(world: &World) -> usize {
    world
        .cells()
        .iter()
        .filter(|i| {
            world.cells().slots(*i).iter().any(|o| {
                o.is_present() && o.kind == mm_core::OrganelleType::Nucleus
            })
        })
        .count()
}

#[test]
#[ignore = "a probe; run it on purpose"]
fn what_an_outcrop_slide_settles_into() {
    let settle: u64 = std::env::var("MM_SETTLE").ok().and_then(|s| s.parse().ok()).unwrap_or(8_000);
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(12_000);

    // The shipped slide is `grid 0` at 4,096 — uniform, sixty-one nuclei a square. The rest hold
    // roughly a thirtieth of that total and vary only how it is arranged, so any difference
    // between them is about *layout* and not about amount.
    // **The amount comes down by shrinking the grains, not by thinning them.**
    //
    // The first pass swept layout at a fixed richness and found nothing, because every arm still
    // held tens of thousands of nuclei's worth for a population of under four thousand. But a
    // nucleus needs its 67 `Q10` *in one square* — phosphate does not move, so a cell draws on
    // the square it stands on and nothing else — which means a small total spread thinly is not
    // scarcity, it is a slide where no square anywhere can raise a nucleus. The only way to hold
    // a small total and still have fertile ground is **fewer, smaller, still-rich deposits**.
    //
    // So richness is pinned well above one nucleus a square and the swept quantity is outcrop
    // *area*. The last column of each label is roughly how many nuclei the whole slide could
    // ever raise, against a settled population of about 3,800.
    let layouts = vec![
        Layout { label: "uniform 4096 (shipped)".into(), grid: 0, size: 0, per_square: 4096 },
        Layout { label: "16 grains of 8sq  ~63k".into(), grid: 4, size: 8, per_square: 4096 },
        Layout { label: "16 grains of 4sq  ~16k".into(), grid: 4, size: 4, per_square: 4096 },
        Layout { label: "16 grains of 2sq  ~3.9k".into(), grid: 4, size: 2, per_square: 4096 },
        Layout { label: "16 grains of 1sq  ~980".into(), grid: 4, size: 1, per_square: 4096 },
        Layout { label: "4 grains of 2sq   ~980".into(), grid: 2, size: 2, per_square: 4096 },
        Layout { label: "36 grains of 1sq  ~2.2k".into(), grid: 6, size: 1, per_square: 4096 },
    ];

    eprintln!("\npredator_introduction's world, phosphorus rearranged; {settle} settling then {ticks} ticks\n");
    eprintln!(
        "{:<26} {:>8} {:>7} {:>6} {:>9} {:>8} {:>7} {:>8} {:>8} {:>8}",
        "layout", "P total", "cells", "area", "mass p50", "press", "clear‰", "nucleated", "births",
        "deaths"
    );
    for layout in &layouts {
        let scenario = world_with(layout);
        let gate = scenario.biology.split_pressure;
        let mut world = World::new(scenario).expect("world");
        let p_total = world.substrate().total_chem()[PHOSPHORUS];
        world.place_community(&[("auto", &asm("genomes/ancestor.mm"), 24)], Placement::Spread);
        world.run(settle);

        // Sampled rather than summed, because the outcrop structure is expected to *erode*:
        // cells carry phosphate off the deposits and a corpse drops it where it fell, so the
        // slide smears its own geography over time. A settled reading alone cannot tell a world
        // that was never patchy from one that has finished homogenising.
        let (mut births, mut deaths) = (0u64, 0u64);
        let mut trail: Vec<(u64, usize, usize)> = Vec::new();
        for step in 0..ticks {
            world.run(1);
            births += u64::from(world.report().biology.births);
            deaths += u64::from(world.report().biology.deaths);
            if (step + 1) % (ticks / 4) == 0 {
                trail.push((settle + step + 1, world.cells().len(), nucleated(&world)));
            }
        }

        let n = world.cells().len();
        if n == 0 {
            eprintln!("{:<26} {:>8}   extinct", layout.label, p_total);
            continue;
        }
        let mut mass: Vec<i32> =
            world.cells().iter().map(|i| world.cells().mass[i] / Q10_ONE).collect();
        mass.sort_unstable();
        let pressure = world.pressure();
        let mut press: Vec<i32> = world.cells().iter().map(|i| pressure.get(i).copied().unwrap_or(0)).collect();
        press.sort_unstable();
        let clear = press.iter().filter(|p| **p <= gate).count();

        eprintln!(
            "{:<26} {:>8} {:>7} {:>5}% {:>9} {:>8} {:>6}‰ {:>8} {:>8} {:>8}",
            layout.label,
            p_total / 1024,
            n,
            area_percent(&world),
            mass[(mass.len() - 1) / 2],
            press[press.len() / 2],
            clear * 1000 / n,
            nucleated(&world),
            births,
            deaths,
        );
        let course: Vec<String> =
            trail.iter().map(|(t, n, nu)| format!("t{t}: {n}/{nu}")).collect();
        eprintln!("      cells/nucleated over time — {}", course.join("   "));
    }
    eprintln!("\n  P total is in whole units; a nucleus at param 40 costs 67 Q10, so 0.065 units");
    eprintln!("  the gate a cell must read at or under to divide: 1024 Q10");
}

/// And the question the whole investigation is for: can a predator invade one of these?
///
/// On the shipped slide it cannot, and the reason is not food — `engulfer.mm` dropped into 3,297
/// settled ancestors eats 125 cells and leaves 3 descendants, blocked by `split_pressure` in
/// 100% of samples (`tests/invasion_probe.rs`). An outcrop slide should differ in the one way
/// that matters: it settles at a quarter to a half of the area, so `pressure` sits at or under
/// the division gate and a well-fed cell can actually put a daughter somewhere.
///
/// It should also differ in a second way that is specific to this world. Phosphate is the only
/// thing a nucleus is made of, a cell without one cannot copy a genome, and only about one cell
/// in six carries one here. So a nucleated cell is both **the only thing that reproduces** and
/// **the only thing worth eating for phosphorus** — and engulfment hands a victim's minerals
/// over whole. Away from a grain there is no other source.
///
/// Note what is deliberately *not* changed: carbon stays at the shipped 400 a square. That is
/// the point of using phosphorus as the governor rather than carbon — bodies can still be big,
/// so a predator can still reach twice its prey's mass, which is exactly what thinning carbon
/// took away (`tests/lean_predator.rs`).
#[test]
#[ignore = "a probe; run it on purpose"]
fn does_a_predator_invade_an_outcrop_slide() {
    let settle: u64 =
        std::env::var("MM_SETTLE").ok().and_then(|s| s.parse().ok()).unwrap_or(20_000);
    let ticks: u64 =
        std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(200_000);

    // **Only the shipped slide, and long.** The first run of this probe went to t=60,000 on
    // three worlds and found the opposite of what it was built to show: the predator invades the
    // *uniform* slide — 13 cells at t=25,000, 93 at t=60,000, 495 meals, prey down 9% — and does
    // worse on both outcrop layouts, because a predator needs a nucleus of its own and where one
    // prey in six carries any phosphorus at all it is the rarer lineage that starves for it.
    //
    // That also settles a question older than this probe. `docs/ZOO.md` §6.2b and
    // `tests/introduction_probe.rs` both report the engulfer stalling at eleven cells, and both
    // stop at t≈28,000 — which is inside the lag. The invasion is not absent, it is slow, and
    // nobody had watched long enough to see it turn.
    //
    // So this now runs one world far past that, to find out where it ends: a predator-prey
    // collapse, a stable ratio, or the predator eating itself out of a slide.
    let worlds = [
        Layout { label: "shipped uniform".into(), grid: 0, size: 0, per_square: 4096 },
    ];

    for layout in &worlds {
        let scenario = world_with(layout);
        let mut world = World::new(scenario).expect("world");
        let mut cohorts = world
            .place_community(&[("prey", &asm("genomes/ancestor.mm"), 24)], Placement::Spread);
        world.run(settle);
        let before = world.cells().len();

        let mut later = world
            .place_community(&[("pred", &asm("genomes/engulfer.mm"), 12)], Placement::Spread);
        cohorts.append(&mut later);

        eprintln!(
            "\n=== {} — engulfer into {before} settled cells, {} nucleated ===",
            layout.label,
            nucleated(&world)
        );
        eprintln!(
            "{:>7} {:>7} {:>10} {:>7} {:>9} {:>8} {:>7} {:>8}",
            "tick", "prey", "nucleated", "pred", "pred p50", "meals", "area", "press"
        );
        let mut meals = 0u64;
        for step in 1..=20 {
            for _ in 0..(ticks / 20) {
                world.run(1);
                meals += u64::from(world.report().ecology.engulfed);
            }
            let census = world.census(&cohorts);
            let n = |k: &str| census.cohort(k).map_or(0, |c| c.cells);
            let pressure = world.pressure();
            let mut press: Vec<i32> = world.cells().iter().map(|i| pressure.get(i).copied().unwrap_or(0)).collect();
            press.sort_unstable();
            let mut pm: Vec<i32> = world
                .cells()
                .iter()
                .filter(|i| {
                    mm_core::census::root_of(world.archive(), world.cells().species[*i])
                        == cohorts.iter().find(|c| c.label == "pred").map_or(u32::MAX, |c| c.root)
                })
                .map(|i| world.cells().mass[i] / Q10_ONE)
                .collect();
            pm.sort_unstable();
            eprintln!(
                "{:>7} {:>7} {:>10} {:>7} {:>9} {:>8} {:>6}% {:>8}",
                settle + step * (ticks / 20),
                n("prey"),
                nucleated(&world),
                n("pred"),
                if pm.is_empty() { 0 } else { pm[(pm.len() - 1) / 2] },
                meals,
                area_percent(&world),
                if press.is_empty() { 0 } else { press[press.len() / 2] },
            );
        }
    }
}

/// Where an outcrop slide actually settles, which the twenty-thousand-tick runs cannot say.
///
/// Every lean arm above was still climbing when its run ended — 967 cells at t=11,000 and 2,366
/// at t=20,000 for the sixteen-grain world. That is the phosphate being carried off the deposits
/// by cells and dropped where they die, which is real and is the point, but it leaves the
/// important question open: **does it plateau, or does biological circulation eventually deliver
/// phosphate everywhere and return the slide to the same jam, only slower?**
///
/// The answer decides whether this is a default or a demonstration. A world that is interesting
/// for twenty thousand ticks and a sediment at two hundred thousand is a trick; one that holds
/// its structure is a design. So this runs the two leanest layouts long, against the shipped
/// slide as the control, and watches for the plateau.
#[test]
#[ignore = "a probe; run it on purpose — it is long"]
fn where_an_outcrop_slide_settles() {
    let ticks: u64 =
        std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(150_000);
    let every: u64 = std::env::var("MM_EVERY").ok().and_then(|s| s.parse().ok()).unwrap_or(15_000);

    let worlds = [
        Layout { label: "shipped uniform".into(), grid: 0, size: 0, per_square: 4096 },
        Layout { label: "16 grains of 1sq".into(), grid: 4, size: 1, per_square: 4096 },
        Layout { label: "4 grains of 2sq".into(), grid: 2, size: 2, per_square: 4096 },
    ];

    for layout in &worlds {
        let scenario = world_with(layout);
        let gate = scenario.biology.split_pressure;
        let mut world = World::new(scenario).expect("world");
        world.place_community(&[("auto", &asm("genomes/ancestor.mm"), 24)], Placement::Spread);

        eprintln!("\n=== {} ===", layout.label);
        eprintln!(
            "{:>8} {:>7} {:>10} {:>6} {:>8} {:>7} {:>9}",
            "tick", "cells", "nucleated", "area", "press", "clear‰", "mass p50"
        );
        for step in 1..=(ticks / every) {
            world.run(every);
            let n = world.cells().len();
            if n == 0 {
                eprintln!("{:>8}   extinct", step * every);
                break;
            }
            let pressure = world.pressure();
            let mut press: Vec<i32> = world.cells().iter().map(|i| pressure.get(i).copied().unwrap_or(0)).collect();
            press.sort_unstable();
            let clear = press.iter().filter(|p| **p <= gate).count();
            let mut mass: Vec<i32> =
                world.cells().iter().map(|i| world.cells().mass[i] / Q10_ONE).collect();
            mass.sort_unstable();
            eprintln!(
                "{:>8} {:>7} {:>10} {:>5}% {:>8} {:>6}‰ {:>9}",
                step * every,
                n,
                nucleated(&world),
                area_percent(&world),
                press[press.len() / 2],
                clear * 1000 / n,
                mass[(mass.len() - 1) / 2],
            );
        }
    }
}
