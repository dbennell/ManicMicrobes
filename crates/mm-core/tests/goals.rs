//! The goals: what this project exists to show, asked of the economy that ships.
//!
//! > An ecosystem worth watching for hours.  (M8)
//!
//! The intention was never one winner. It was a slide with different species on it, making
//! different livings — plants, grazers, scavengers, hunters that roam and hunters that wait — and
//! the interesting result is which of them a world can hold. For most of the project's life it
//! held plants: the default suite defended the numbers that produced that, and the tests that
//! asked whether anything else could live were `#[ignore]`d and never ran. These are those tests,
//! made the main signal (`CLAUDE.md`, "Test groups").
//!
//! Every test here is a goal: `#[ignore]`d, run nightly by `cargo goals`, against the **latest**
//! economy, over ten fixed seeds and every curated world at 60,000 ticks — the length `docs/ZOO.md`
//! §10.15 found a predator's curve needs before anything about it can be read. Each passes "in at
//! least seven of ten seeds", which is CLAUDE.md's form for a stochastic result.
//!
//! **A goal failing is a finding, not a bug to tune away.** Say which parameter appears to be
//! starving the result, and write it down; do not move a threshold here to make the night green.
//!
//! ```text
//! cargo goals                                          # everything, the nightly run
//! MM_GOAL_TICKS=20000 MM_GOAL_SEEDS=3 cargo test --release -p mm-core --test goals \
//!     -- --ignored --nocapture                         # a quick look, not a result
//! ```

mod common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use mm_core::ruleset::RulesetLibrary;
use mm_core::{Placement, Scenario, World};

/// The worlds: every curated world in the library — the same list `m8_ecology`'s
/// `acceptance_no_degenerate_optimum` is asked of, kept in step with `scenarios/` by
/// `the_library_list_is_the_scenarios_directory`. It was nine hand-picked worlds, "one of each
/// kind"; a goal about whether the ranking differs by world should not depend on someone's choice
/// of which worlds to ask.
const WORLDS: [&str; 21] = [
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
    "the_lean_water.ron",
    "the_short_night.ron",
    "the_shallows.ron",
    "the_tide.ron",
    "the_scattering.ron",
    "the_nitrogen_desert.ron",
    "the_open_water.ron",
    "the_slow_gyre.ron",
];

const SEEDS: [u64; 10] = [
    0x60A1, 0x60A2, 0x60A3, 0x60A4, 0x60A5, 0x60A6, 0x60A7, 0x60A8, 0x60A9, 0x60AA,
];

/// Seven of ten, every goal.
const NEEDED: usize = 7;

/// A share worth calling a presence, permille.
const PRESENT: u32 = 50;

/// The ways of making a living the library ships, as genomes. Labels are the census's, and are
/// read off loadouts and descent — nothing in the engine knows what any of them is.
const ARCHETYPES: [(&str, &str); 8] = [
    ("auto", "ancestor.mm"),
    // The simplest way to live without light: eat what the plants spill.
    ("osmo", "osmotroph.mm"),
    ("scav", "scavenger.mm"),
    ("hunt", "sentinel.mm"),
    ("filt", "sponge.mm"),
    ("engulf", "engulfer.mm"),
    ("ghoul", "ghoul.mm"),
    ("stalk", "stalker.mm"),
];

/// The armed ones: a spike and the will to use it.
const ARMED: [&str; 2] = ["hunt", "stalk"];

/// One lineage at the end of a bout, counted by **working** cells.
///
/// A working cell has an active mitochondrion or an active chloroplast — an engine to live on. The
/// first version of these goals counted every cell, and `heterotroph_probe::what_the_pale_lineages_
/// are` found that 60–80% of some lineages were hulks with neither: old, inert, spending an energy
/// endowment they cannot replace. A lineage made of hulks is not a way of making a living, and
/// counting it flattered every goal that asks how many ways there are.
struct Lineage {
    label: &'static str,
    /// Working cells.
    cells: u32,
    /// Working cells that burn what they did not fix: an active mitochondrion, no active
    /// chloroplast. Whatever they burn, they ate — swallowed, digested, or absorbed.
    heterotrophs: u32,
}

impl Lineage {
    /// Lives by eating rather than by light: most of its working cells have an engine and no
    /// light-gathering machinery.
    fn heterotroph(&self) -> bool {
        self.cells > 0 && self.heterotrophs * 2 > self.cells
    }
}

struct Bout {
    world: &'static str,
    seed: u64,
    total: u32,
    lineages: Vec<Lineage>,
    /// Deaths and cell-ticks over the second half of the run, once the slide has settled.
    deaths: u64,
    cell_ticks: u64,
    /// Cells eaten whole by anything: swallowed, or killed by a spike and eaten.
    meals: u64,
}
// `total` is the working cells of the seeded lineages — what every share is out of.

impl Bout {
    fn share(&self, label: &str) -> u32 {
        let cells = self.lineages.iter().find(|l| l.label == label).map_or(0, |l| l.cells);
        if self.total == 0 {
            0
        } else {
            cells * 1000 / self.total
        }
    }

    fn present(&self) -> Vec<&'static str> {
        self.lineages
            .iter()
            .filter(|l| self.share(l.label) >= PRESENT)
            .map(|l| l.label)
            .collect()
    }

    fn winner(&self) -> Option<&'static str> {
        self.lineages.iter().filter(|l| l.cells > 0).max_by_key(|l| l.cells).map(|l| l.label)
    }

    fn line(&self) -> String {
        let shares: Vec<String> =
            self.lineages.iter().map(|l| format!("{} {:>4}", l.label, self.share(l.label))).collect();
        let turnover = if self.cell_ticks == 0 { 0 } else { self.deaths * 1_000_000 / self.cell_ticks };
        let heterotrophs: Vec<&str> =
            self.lineages.iter().filter(|l| l.cells > 0 && l.heterotroph()).map(|l| l.label).collect();
        format!(
            "{:<22} seed {:#06x} {:>5} cells | {} | {turnover:>5} deaths/M cell-ticks, {} meals | \
             heterotrophs {heterotrophs:?}",
            self.world,
            self.seed,
            self.total,
            shares.join("  "),
            self.meals
        )
    }
}

fn library() -> RulesetLibrary {
    let mut lib = RulesetLibrary::new();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rulesets");
    for entry in std::fs::read_dir(dir).expect("rulesets") {
        let path = entry.expect("entry").path();
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
        lib.insert(&stem, &std::fs::read_to_string(&path).expect("ruleset")).expect("parses");
    }
    lib
}

fn genome(name: &str) -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../genomes").join(name);
    mm_asm::assemble(&std::fs::read_to_string(path).expect("genome")).expect("assembles").bytes
}

fn bout(world: &'static str, seed: u64, ticks: u64, lib: &RulesetLibrary) -> Bout {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scenarios").join(world);
    // The latest economy, the scenario's own ruleset: the world a front end would open.
    let scenario = lib.load_scenario(&std::fs::read_to_string(path).expect("world")).expect("loads");
    let mut w = World::new(Scenario { seed, ..scenario }).expect("world");
    let bytes: Vec<(&str, Vec<u8>)> = ARCHETYPES.iter().map(|(l, g)| (*l, genome(g))).collect();
    let members: Vec<(&str, &[u8], u32)> =
        bytes.iter().map(|(l, b)| (*l, b.as_slice(), 8u32)).collect();
    let cohorts = w.place_community(&members, Placement::Spread);

    w.run(ticks / 2);
    let (mut deaths, mut cell_ticks, mut meals) = (0u64, 0u64, 0u64);
    for _ in 0..(ticks - ticks / 2) {
        w.run(1);
        let r = w.report();
        deaths += u64::from(r.biology.deaths);
        cell_ticks += u64::from(r.population);
        meals += u64::from(r.ecology.engulfed) + u64::from(r.ecology.captured);
        if w.cells().is_empty() {
            break;
        }
    }

    let census = w.census(&cohorts);
    let active = |i: usize, kind: mm_core::OrganelleType| {
        w.cells().slots(i).iter().any(|o| o.kind == kind && o.is_active())
    };
    let lineages: Vec<Lineage> = ARCHETYPES
        .iter()
        .map(|(label, _)| {
            let Some(root) = census.cohort(label).map(|r| r.root) else {
                return Lineage { label, cells: 0, heterotrophs: 0 };
            };
            let (mut cells, mut heterotrophs) = (0u32, 0u32);
            for i in w.cells().iter() {
                if mm_core::census::root_of(w.archive(), w.cells().species[i]) != root {
                    continue;
                }
                let burns = active(i, mm_core::OrganelleType::Mitochondrion);
                let fixes = active(i, mm_core::OrganelleType::Chloroplast);
                if burns || fixes {
                    cells += 1;
                    heterotrophs += u32::from(burns && !fixes);
                }
            }
            Lineage { label, cells, heterotrophs }
        })
        .collect();
    let total = lineages.iter().map(|l| l.cells).sum();
    Bout { world, seed, total, lineages, deaths, cell_ticks, meals }
}

/// Every bout, computed once per process and shared by every goal: every world by ten seeds is
/// the expensive part, and the goals are different questions asked of the same runs.
fn bouts() -> &'static [Bout] {
    static BOUTS: OnceLock<Vec<Bout>> = OnceLock::new();
    BOUTS.get_or_init(|| {
        let ticks = common::env_usize("MM_GOAL_TICKS", 60_000) as u64;
        let seeds = common::env_usize("MM_GOAL_SEEDS", SEEDS.len()).min(SEEDS.len());
        // `MM_GOAL_WORLDS=a.ron,b.ron`: a quick look at some worlds. Not a result — the goals are
        // asked of all of them.
        let only = std::env::var("MM_GOAL_WORLDS").ok();
        let jobs: Vec<(&'static str, u64)> = SEEDS[..seeds]
            .iter()
            .flat_map(|s| WORLDS.iter().map(move |w| (*w, *s)))
            .filter(|(w, _)| only.as_deref().is_none_or(|o| o.split(',').any(|x| x == *w)))
            .collect();
        let lib = library();
        let next = AtomicUsize::new(0);
        let done: Mutex<Vec<Bout>> = Mutex::new(Vec::new());
        let workers = std::thread::available_parallelism().map_or(4, |n| n.get()).min(jobs.len());
        // Bouts are independent worlds, each deterministic in itself; running them side by side
        // changes nothing about any of them, and the results are sorted before anyone reads them.
        std::thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(world, seed)) = jobs.get(k) else { break };
                    let b = bout(world, seed, ticks, &lib);
                    eprintln!("{}", b.line());
                    done.lock().expect("lock").push(b);
                });
            }
        });
        let mut out = done.into_inner().expect("lock");
        out.sort_by_key(|b| (b.seed, WORLDS.iter().position(|w| *w == b.world)));
        out
    })
}

fn by_seed() -> Vec<(u64, Vec<&'static Bout>)> {
    let mut out: Vec<(u64, Vec<&Bout>)> = Vec::new();
    for b in bouts() {
        match out.last_mut() {
            Some((s, v)) if *s == b.seed => v.push(b),
            _ => out.push((b.seed, vec![b])),
        }
    }
    out
}

/// Count the seeds a judgement passes on, print the verdict per seed, and assert seven of ten.
fn goal(name: &str, judge: impl Fn(&[&Bout]) -> (bool, String)) {
    let seeds = by_seed();
    let mut passed = 0;
    for (seed, bouts) in &seeds {
        let (ok, why) = judge(bouts);
        println!("GOAL {name} seed {seed:#06x}: {} — {why}", if ok { "yes" } else { "no" });
        passed += usize::from(ok);
    }
    let needed = NEEDED * seeds.len() / SEEDS.len();
    println!("GOAL {name}: {passed} of {} seeds (needs {needed})", seeds.len());
    assert!(
        passed >= needed.max(1),
        "{name}: held on {passed} of {} seeds, needs {needed}. A finding, not a bug to tune away — \
         say which parameter appears to be starving it.",
        seeds.len()
    );
}

/// More than one way of making a living, in most worlds.
#[test]
#[ignore = "goal: nightly, the latest economy, 21 worlds x 10 seeds x 60,000 ticks"]
fn acceptance_more_than_one_way_to_live() {
    goal("more than one way to live", |bouts| {
        let mixed = bouts
            .iter()
            .filter(|b| b.present().len() >= 2 && b.lineages.iter().all(|l| b.share(l.label) < 950))
            .count();
        // (Shares are of working cells; a world of hulks has none and holds nothing.)
        (mixed * 2 >= bouts.len(), format!("{mixed} of {} worlds hold two strategies or more", bouts.len()))
    });
}

/// The same physics, a different answer in a different world (`docs/ZOO.md` §8).
#[test]
#[ignore = "goal: nightly, the latest economy, 21 worlds x 10 seeds x 60,000 ticks"]
fn acceptance_the_ranking_differs_by_world() {
    goal("the ranking differs by world", |bouts| {
        let winners: Vec<&str> = bouts.iter().filter_map(|b| b.winner()).collect();
        let mut distinct = winners.clone();
        distinct.sort_unstable();
        distinct.dedup();
        let top = distinct.iter().map(|w| winners.iter().filter(|x| *x == w).count()).max().unwrap_or(0);
        (
            distinct.len() >= 2 && top * 4 < winners.len() * 3,
            format!("winners {winners:?}"),
        )
    });
}

/// Somewhere, a lineage lives by eating rather than by light.
///
/// A lineage counts when it is present and most of its working cells burn what they did not fix
/// — an active mitochondrion and no active chloroplast. Whether what they burn was swallowed,
/// digested or absorbed from the water does not matter; all three are eating.
///
/// Two earlier forms were wrong in opposite directions, and both are in `docs/ECONOMY.md` §20.4.
/// "Mostly without a chloroplast" counted hulks, which have no engine at all. "And mostly with a
/// stomach or a spike" excluded the osmotroph, which is the commonest heterotroph there is.
#[test]
#[ignore = "goal: nightly, the latest economy, 21 worlds x 10 seeds x 60,000 ticks"]
fn acceptance_something_lives_by_eating() {
    goal("something lives by eating", |bouts| {
        let found: Vec<String> = bouts
            .iter()
            .flat_map(|b| {
                b.lineages
                    .iter()
                    .filter(|l| b.share(l.label) >= PRESENT && l.heterotroph())
                    .map(move |l| format!("{} in {}", l.label, b.world))
            })
            .collect();
        (!found.is_empty(), format!("heterotroph lineages present: {found:?}"))
    });
}

/// Somewhere, an armed lineage holds its own on a slide where cells are being eaten.
#[test]
#[ignore = "goal: nightly, the latest economy, 21 worlds x 10 seeds x 60,000 ticks"]
fn acceptance_a_hunter_holds_its_own() {
    goal("a hunter holds its own", |bouts| {
        let found: Vec<String> = bouts
            .iter()
            .filter(|b| b.meals > 0)
            .flat_map(|b| {
                ARMED
                    .iter()
                    .filter(|a| b.share(a) >= PRESENT)
                    .map(move |a| format!("{a} in {} ({} meals)", b.world, b.meals))
            })
            .collect();
        (!found.is_empty(), format!("{found:?}"))
    });
}

/// A settled slide keeps turning over: things die, and the room and the bodies are used.
///
/// Asked of the *worst* worlds rather than the median. A slide that has jammed solid is a
/// photograph — `docs/ZOO.md` §10.2 found one on the soup and rival light making another with no
/// deaths at all — and a median hides one or two of those behind busy neighbours. The first version
/// of this goal asked for a median of 195 deaths per million cell-ticks, and economy 1 passed it
/// while the thicket sat at zero; it was measuring the wrong end. A photograph here is a world
/// that has died out, or has cells on it and fewer than 30 deaths per million cell-ticks once settled — one death per
/// thirty-odd thousand cell-ticks, a slide where almost nothing happens for as long as anyone
/// watches — and at most one world in eight may be one.
#[test]
#[ignore = "goal: nightly, the latest economy, 21 worlds x 10 seeds x 60,000 ticks"]
fn acceptance_the_slide_turns_over() {
    goal("the slide turns over", |bouts| {
        // A world that has died out counts as frozen. An empty slide does not turn over, and
        // leaving it out let a 24,000-tick lifespan pass this goal by emptying the three worlds
        // that were hardest to keep alive (`docs/ECONOMY.md` §22).
        let rates: Vec<(&str, u64)> = bouts
            .iter()
            .map(|b| {
                let rate = if b.total == 0 || b.cell_ticks == 0 {
                    0
                } else {
                    b.deaths * 1_000_000 / b.cell_ticks
                };
                (b.world, rate)
            })
            .collect();
        let photographs: Vec<&(&str, u64)> = rates.iter().filter(|(_, r)| *r < 30).collect();
        // At most one world in eight, as a fraction, so the bar is the same however many worlds
        // the library holds.
        (photographs.len() * 8 <= rates.len().max(1), format!("photographs {photographs:?}"))
    });
}
