//! Does the slide have a history, or is it a jam?
//!
//! `docs/ECONOMY.md` §14.5 measured the thing a person actually complains about when they say
//! the microscope is dull, and named it exactly:
//!
//! > A saturated slide is not an equilibrium with vacancies being competed for. **It is a jam of
//! > near-immortal cells**, and a world where nothing dies is a world with no selection in it,
//! > whatever its mutation rate.
//!
//! `docs/ZOO.md` §5 then evaluated every environmental dial on one axis — *which archetype wins*
//! — and concluded rival light is neutral-to-harmful. That is a fair reading of composition and
//! it is the wrong question for this one. Composition says who is on the slide at tick 10,000;
//! **turnover says whether anything happened on the way there**, and the two come apart: a world
//! can be 100% autotroph and still be worth watching if the autotrophs are dying and being
//! replaced, and a world can hold four archetypes in fixed proportions and be a photograph.
//!
//! So this measures the axis nobody has measured. Per arm, over a settled slide:
//!
//! * **deaths per thousand cell-ticks** — the turnover rate. §14.5's figure is about 1%/1000.
//! * **refused divisions per birth** — how blocked the slide is. §14.5 had 119,134 against 121.
//! * **mean age, and the p90** — a jam's mean age climbs without limit.
//! * **the population's own swing** — peak against trough after settling. A flat line is a
//!   photograph however many cells are in it.
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test turnover_probe -- --ignored --nocapture
//! MM_WORLD=scenarios/soup.ron MM_TICKS=40000 cargo test --release -p mm-core \
//!     --test turnover_probe -- --ignored --nocapture
//! ```

use mm_core::{Placement, Scenario, World};

fn root(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

fn asm(genome: &str) -> Vec<u8> {
    let source = std::fs::read_to_string(root(genome)).expect("genome");
    mm_asm::assemble(&source).expect("assemble").bytes
}

/// One arm: a name, and what it changes about the rules.
///
/// A closure rather than a struct of dials, because the arms are not variations on one
/// parameter — they are four different theories of why the slide stopped, and each wants to
/// reach a different corner of the config.
struct Arm {
    name: &'static str,
    rules: fn(&mut Scenario),
}

/// What a bout produced.
struct Reading {
    arm: &'static str,
    settled: u32,
    peak: u32,
    trough: u32,
    deaths: u64,
    births: u64,
    refused: u64,
    mean_age: u64,
    p90_age: u32,
    engulfed: u64,
    /// Lineage shares in permille, in cohort order: auto, engulf, scav. Composition and
    /// turnover are different axes and this probe exists because they were being confused —
    /// so it reports both, side by side, from one run.
    shares: Vec<u32>,
}

#[test]
#[ignore = "a probe; run it on purpose"]
fn does_the_slide_turn_over() {
    let world_path =
        std::env::var("MM_WORLD").unwrap_or_else(|_| "scenarios/predator_introduction.ron".into());
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(30_000);
    // Measurement starts after the slide has filled, because the interesting claim is about a
    // *settled* slide. A growth curve turns over trivially and tells nobody anything.
    let settle: u64 = std::env::var("MM_SETTLE").ok().and_then(|s| s.parse().ok()).unwrap_or(8_000);

    // Four theories of why the slide stopped, and the control.
    //
    // `rival_light` and `crowding` are `docs/ZOO.md` §1's two candidate dials. The `wear` arms
    // are the one this probe was written to test: `background_damage` is what `metabolism.rs`
    // calls "senescence with a cause", it sits at 4 against a `repair_per_tick` of 50, and on a
    // slide where light is free every cell can afford to mend itself forever. Raising it is the
    // only dial in the tree that kills a cell which is *earning* — and a vacancy is the thing
    // the slide has none of.
    let arms = [
        Arm { name: "default", rules: |_s| {} },
        Arm {
            name: "rival_light",
            rules: |s| {
                s.biology.metabolism.rates.light_occlusion = 128;
                s.biology.metabolism.rates.rigidity_gain = 16_384;
            },
        },
        Arm {
            name: "crowding",
            rules: |s| s.biology.ecology.crowding_damage = 1024 / 64,
        },
        Arm {
            name: "wear x4",
            rules: |s| s.biology.metabolism.rates.background_damage = 16,
        },
        Arm {
            name: "wear x16",
            rules: |s| s.biology.metabolism.rates.background_damage = 64,
        },
        Arm {
            name: "wear x64",
            rules: |s| s.biology.metabolism.rates.background_damage = 256,
        },
    ];

    let mut readings: Vec<Reading> = Vec::new();
    for arm in &arms {
        let text = std::fs::read_to_string(root(&world_path)).expect("scenario");
        let mut scenario = Scenario::from_ron(&text).expect("parse");
        (arm.rules)(&mut scenario);
        let mut world = World::new(scenario).expect("world");

        // A community, not a monoculture, so that "nothing eats anything" is a finding about
        // the world rather than about who was seeded. `place_community` is the front ends' own
        // path — see `seed_into` in `mm-app`.
        let ancestor = asm("genomes/ancestor.mm");
        let engulfer = asm("genomes/engulfer.mm");
        let scavenger = asm("genomes/scavenger.mm");
        let cohorts = world.place_community(
            &[
                ("auto", ancestor.as_slice(), 24),
                ("engulf", engulfer.as_slice(), 8),
                ("scav", scavenger.as_slice(), 8),
            ],
            Placement::Spread,
        );

        world.run(settle);
        let settled = world.cells().len() as u32;

        let (mut deaths, mut births, mut refused, mut engulfed) = (0u64, 0u64, 0u64, 0u64);
        let (mut peak, mut trough) = (0u32, u32::MAX);
        // Cell-ticks, so the turnover rate is a rate rather than a count that scales with how
        // many cells happened to be alive.
        let mut cell_ticks = 0u64;
        for _ in 0..ticks {
            world.run(1);
            let r = world.report();
            deaths += u64::from(r.biology.deaths);
            births += u64::from(r.biology.births);
            refused += u64::from(r.biology.failed_splits);
            engulfed += u64::from(r.ecology.engulfed);
            let n = world.cells().len() as u32;
            peak = peak.max(n);
            trough = trough.min(n);
            cell_ticks += u64::from(n);
        }

        let mut ages: Vec<u32> = world.cells().iter().map(|i| world.cells().age[i]).collect();
        ages.sort_unstable();
        let mean_age = if ages.is_empty() {
            0
        } else {
            ages.iter().map(|a| u64::from(*a)).sum::<u64>() / ages.len() as u64
        };
        let p90_age = if ages.is_empty() { 0 } else { ages[(ages.len() - 1) * 9 / 10] };

        // Deaths per thousand cell-ticks: the one number that says whether the slide has a
        // history. Scaled by a thousand again so it reads as a small integer rather than a
        // fixed-point fraction nobody can compare at a glance.
        let per_million = if cell_ticks == 0 { 0 } else { deaths * 1_000_000 / cell_ticks };
        eprintln!(
            "{:<12} settled {settled:>6}  deaths {deaths:>7}  births {births:>7}  \
             refused {refused:>10}  turnover {per_million:>5}/M cell-ticks  \
             mean age {mean_age:>6}  swallowed {engulfed}",
            arm.name
        );

        let census = world.census(&cohorts);
        let shares: Vec<u32> = census.cohorts.iter().map(|c| c.share(census.total)).collect();

        readings.push(Reading {
            arm: arm.name,
            settled,
            peak,
            trough,
            deaths,
            births,
            refused,
            mean_age,
            p90_age,
            engulfed,
            shares,
        });
    }

    eprintln!("\n{world_path}, {ticks} ticks after {settle} settling\n");
    eprintln!(
        "{:<12} {:>7} {:>7} {:>6} {:>8} {:>8} {:>11} {:>8} {:>9}  {:>6} {:>6} {:>6}",
        "arm", "settled", "peak", "swing", "deaths", "births", "refused", "mean age",
        "swallowed", "auto", "engulf", "scav"
    );
    for r in &readings {
        let swing = if r.peak == 0 {
            0
        } else {
            // Peak-to-trough as a percentage of the peak: a photograph is 0, a boom-bust is large.
            (u64::from(r.peak - r.trough) * 100 / u64::from(r.peak)) as u32
        };
        let share = |k: usize| r.shares.get(k).copied().unwrap_or(0);
        eprintln!(
            "{:<12} {:>7} {:>7} {:>5}% {:>8} {:>8} {:>11} {:>8} {:>9}  {:>5}‰ {:>5}‰ {:>5}‰",
            r.arm,
            r.settled,
            r.peak,
            swing,
            r.deaths,
            r.births,
            r.refused,
            r.mean_age,
            r.engulfed,
            share(0),
            share(1),
            share(2),
        );
        let _ = r.p90_age;
        let _ = r.trough;
    }
}
