//! Why a predator dropped into a full slide eats well and never multiplies.
//!
//! `tests/introduction_probe.rs` measured the outcome and the outcome is strange:
//! `engulfer.mm` into 3,297 settled ancestors goes from 90 meals to 215 between tick 14,000 and
//! tick 28,000 — **125 cells eaten** — and from 8 predators to 11. Its p90 mass sits at 206 the
//! whole time, which is `q10(membrane.param)`, its growth cap. So it is eating, it is full, and
//! it is not dividing.
//!
//! `docs/ZOO.md` §6.2 read that history as a feeding problem and built internal digestion to fix
//! it; §6.2a read the survivor as an upkeep problem. Neither is what the numbers above say. A
//! cell that has eaten 125 others and is pinned at its maximum mass is not short of food or of
//! energy. It is short of **somewhere to put a daughter**, and this probe is about that.
//!
//! # What it is, measured, and what it is not
//!
//! The first suspicion was that engulfment tightens the crowd — the predator absorbs the
//! victim's volume, so the neighbourhood never loosens. **That is arithmetically false and worth
//! recording as false.** `biology::radius` is `Q10_ONE/4 + sqrt(mass)*Q10_ONE/8`, so every cell
//! carries a constant quarter-square whatever it weighs, and consolidating two bodies into one
//! *reduces* combined area: a mass-60 prey into a mass-146 predator frees about 2.9 squares of
//! the 4.7 the prey occupied. Eating does make room.
//!
//! What the readings actually show is that the room is irrelevant, because the gate is nowhere
//! near it. On a settled slide `pressure` sits at **3,856–5,188 `Q10` for ancestors and
//! 3,500–6,775 for predators**, against a `split_pressure` of **1,024**. Everything is three to
//! five times over the gate, all the time. The predator is not being singled out; **nothing on
//! the slide can divide**, which is the same fact as the 190 refusals per birth in
//! `tests/turnover_probe.rs` and the same fact as `docs/ECONOMY.md` §14.5's "jam of
//! near-immortal cells".
//!
//! Loosening the gate does not help and is instructive about why. At `split_pressure` 3× the
//! ancestors reach 7,593 cells at mass p90 109 instead of 3,751 at p90 87 — and the predator
//! then eats **nothing at all**, because `engulf_ratio` wants twice the victim's bulk and the
//! prey have outgrown it. The packing gate sets the prey's size distribution, and the prey's
//! size distribution decides whether predation is possible. At the gate off entirely, the slide
//! holds 102,225 cells: the field of shards the gate exists to prevent.
//!
//! So the question this probe now asks is not "which gate stops the predator" but **"is there a
//! world whose slide is not a sediment"**, and it asks it by invading four of them.
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test invasion_probe -- --ignored --nocapture
//! ```

use mm_core::census::{root_of, Cohort};
use mm_core::fixed::Q10_ONE;
use mm_core::ruleset::RulesetLibrary;
use mm_core::{Placement, World};

fn library() -> RulesetLibrary {
    let mut lib = RulesetLibrary::new();
    for entry in std::fs::read_dir(root("rulesets")).expect("rulesets/") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "ron") {
            let stem = path.file_stem().expect("stem").to_string_lossy().to_string();
            let text = std::fs::read_to_string(&path).expect("ruleset");
            lib.insert(&stem, &text).expect("parse ruleset");
        }
    }
    lib
}

fn root(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

fn asm(genome: &str) -> Vec<u8> {
    let source = std::fs::read_to_string(root(genome)).expect("genome");
    mm_asm::assemble(&source).expect("assemble").bytes
}

/// Which of `try_split`'s three gates each cell of a cohort is sitting behind.
///
/// Read off the arena rather than off `BiologyReport`, and that is the point. The report's
/// counters are per *slide*, so eight predators among three thousand ancestors contribute a
/// fraction of a percent to them and no amount of running longer separates the two. The gates
/// themselves are pure functions of state a caller can read — energy against
/// `division_energy`, mass against twice `division_matter`, pressure against `split_pressure` —
/// so asking each predator directly is both exact and free.
///
/// Returns (cells, poor, small, wedged, clear): a cell is counted against the *first* gate it
/// fails, in `try_split`'s own order, because that is the one it is actually stopped by.
fn gates(world: &World, cohorts: &[Cohort], label: &str) -> (u32, u32, u32, u32, u32) {
    let census = world.census(cohorts);
    let Some(reading) = census.cohort(label) else {
        return (0, 0, 0, 0, 0);
    };
    let want = reading.root;
    let config = &world.scenario().biology;
    let pressure = world.pressure();
    let (mut poor, mut small, mut wedged, mut clear) = (0, 0, 0, 0);
    let mut n = 0;
    for i in world.cells().iter() {
        if root_of(world.archive(), world.cells().species[i]) != want {
            continue;
        }
        n += 1;
        let squeezed = pressure.get(i).copied().unwrap_or(0);
        if world.cells().energy[i] < config.division_energy {
            poor += 1;
        } else if world.cells().mass[i] < config.division_matter.saturating_mul(2) {
            small += 1;
        } else if config.split_pressure > 0 && squeezed > config.split_pressure {
            wedged += 1;
        } else {
            clear += 1;
        }
    }
    (n, poor, small, wedged, clear)
}

/// Mass and pressure percentiles for one cohort, in whole units and `Q10` respectively.
fn readings(world: &World, cohorts: &[Cohort], label: &str) -> (u32, i32, i32, i32, i32) {
    let census = world.census(cohorts);
    let Some(reading) = census.cohort(label) else {
        return (0, 0, 0, 0, 0);
    };
    if reading.cells == 0 {
        return (0, 0, 0, 0, 0);
    }
    let want = reading.root;
    let pressure = world.pressure();
    let mut mass: Vec<i32> = Vec::new();
    let mut press: Vec<i32> = Vec::new();
    for i in world.cells().iter() {
        if root_of(world.archive(), world.cells().species[i]) == want {
            mass.push(world.cells().mass[i] / Q10_ONE);
            press.push(pressure.get(i).copied().unwrap_or(0));
        }
    }
    mass.sort_unstable();
    press.sort_unstable();
    let pick = |v: &[i32], q: usize| v[(v.len() - 1) * q / 100];
    (reading.cells, pick(&mass, 50), pick(&mass, 90), pick(&press, 50), pick(&press, 90))
}

/// One world to try invading, and under which rules.
///
/// The prediction being tested: an invader needs a *vacancy*, `tests/turnover_probe.rs` measured
/// vacancies as deaths per million cell-ticks, and the two worlds differ by more than an order
/// of magnitude on it — soup 65 and 0, the vent 312 and 1,188. If the jam is what stops an
/// invasion then the vent should be invadable and `predator_introduction` should not, with no
/// change to the predator at all.
struct Arm {
    name: &'static str,
    world: &'static str,
    ruleset: &'static str,
    /// Divisor on the world's seeded structural carbon. 1 is the scenario as shipped.
    ///
    /// `tests/lean_slide.rs` is why this is here. Every shipped world seeds thirty to sixty
    /// times more structural carbon than its slide has room for — at carrying capacity the soup
    /// holds 3% of its own carbon in bodies — so the slide is bound by area and every cell reads
    /// four times the division gate. Thin the carbon and `pressure` p50 falls from 4,096 to 215,
    /// under the gate of 1,024, and 865 permille of the population becomes free to divide.
    /// The prediction is that *that* is the slide an invader can get into.
    carbon: i64,
}

#[test]
#[ignore = "a probe; run it on purpose"]
fn what_stops_the_predator_dividing() {
    let settle: u64 = std::env::var("MM_SETTLE").ok().and_then(|s| s.parse().ok()).unwrap_or(8_000);
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(20_000);

    // `split_pressure` ships at `q10(1)` — one neighbour's worth of bottomed-out contact — and
    // the sweep behind that number is in its own doc comment. Three was the old value and is
    // known to overpack the slide to 243% of its area; zero switches the gate off entirely.
    // Neither is a proposal. They are here to say whether this gate is what is holding the
    // predator, because if it is not, the answer is somewhere else entirely.
    let arms = [
        Arm {
            name: "as shipped",
            world: "scenarios/predator_introduction.ron",
            ruleset: "",
            carbon: 1,
        },
        Arm {
            name: "carbon /16",
            world: "scenarios/predator_introduction.ron",
            ruleset: "",
            carbon: 16,
        },
        Arm {
            name: "carbon /32",
            world: "scenarios/predator_introduction.ron",
            ruleset: "",
            carbon: 32,
        },
        Arm {
            name: "carbon /64",
            world: "scenarios/predator_introduction.ron",
            ruleset: "",
            carbon: 64,
        },
    ];
    let lib = library();

    for arm in &arms {
        let text = std::fs::read_to_string(root(arm.world)).expect("scenario");
        let mut scenario = lib
            .load_scenario_as(&text, if arm.ruleset.is_empty() { None } else { Some(arm.ruleset) })
            .expect("scenario");
        if arm.carbon != 1 {
            let structural = scenario.biology.structural_chemical;
            for s in &mut scenario.seeding {
                if let mm_core::scenario::Seeding::Uniform { chemical, per_square } = s {
                    if *chemical == structural {
                        *per_square = (i64::from(*per_square) / arm.carbon) as i32;
                    }
                }
            }
        }
        let mut world = World::new(scenario).expect("world");

        let mut cohorts =
            world.place_community(&[("ancestor", &asm("genomes/ancestor.mm"), 24)], Placement::Spread);
        world.run(settle);
        let settled = world.cells().len();

        let mut later =
            world.place_community(&[("predator", &asm("genomes/engulfer.mm"), 12)], Placement::Spread);
        cohorts.append(&mut later);

        eprintln!("\n=== {} — engulfer into {settled} settled ancestors ===", arm.name);
        eprintln!(
            "{:>7} {:>8} {:>7} {:>16} {:>16} {:>7} {:>28} {:>7}",
            "tick", "ancestor", "pred", "prd mass p50/p90", "prd press p50/p90",
            "meals", "predators poor/small/wedged/clear", "anc p50"
        );
        let mut meals = 0u64;
        for step in 1..=10 {
            for _ in 0..(ticks / 10) {
                world.run(1);
                meals += u64::from(world.report().ecology.engulfed);
            }
            let (an, am50, _am90, _ap50, _ap90) = readings(&world, &cohorts, "ancestor");
            let (pn, pm50, pm90, pp50, pp90) = readings(&world, &cohorts, "predator");
            let (_g, poor, small, wedged, clear) = gates(&world, &cohorts, "predator");
            eprintln!(
                "{:>7} {:>8} {:>7} {:>8}/{:<7} {:>8}/{:<7} {:>7} {:>10}/{}/{}/{:<11} {:>7}",
                settle + step * (ticks / 10),
                an,
                pn,
                pm50,
                pm90,
                pp50,
                pp90,
                meals,
                poor,
                small,
                wedged,
                clear,
                am50,
            );
        }
        // The threshold, printed beside the readings, because a pressure figure means nothing
        // without the number it is being compared against.
        let b = &world.scenario().biology;
        eprintln!(
            "  gates: energy >= {}, mass >= {}, pressure <= {} Q10",
            b.division_energy,
            b.division_matter.saturating_mul(2),
            b.split_pressure
        );
    }
}
