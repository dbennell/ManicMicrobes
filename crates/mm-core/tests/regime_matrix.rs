//! The regime matrix: the whole library, twice, with the same archetypes seeded into each world.
//!
//! `docs/ZOO.md` §5 quotes a table from this file and the file did not exist — the numbers were
//! taken by a harness that was never committed, which is why §7's step 2 ("re-run the matrix
//! against cells that can actually eat") had nothing to re-run. This is that harness.
//!
//! The claim it is built to test is deliberately **not** "the heterotroph is viable". It is
//! `docs/ZOO.md` §8's guardrail: *the ranking differs by regime*. A world where one archetype
//! tops every column is a world with one answer, however many organelles it offers. There is no
//! fitness function here and this asserts nothing about which strategy is good.
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test regime_matrix -- --ignored --nocapture
//! MM_ONLY=soup,the_vent MM_TICKS=20000 cargo test --release -p mm-core --test regime_matrix \
//!     -- --ignored --nocapture
//! ```
//!
//! `MM_ONLY` picks scenarios by stem, `MM_TICKS` the bout length, `MM_FOUNDERS` the cohort size,
//! `MM_ARMS` the rulesets to run (comma-separated, an empty entry meaning the scenario's own).

use mm_core::census::Cohort;
use mm_core::ruleset::RulesetLibrary;
use mm_core::{Placement, World};

fn root(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

fn asm(genome: &str) -> Vec<u8> {
    let source = std::fs::read_to_string(root(genome)).expect("genome");
    mm_asm::assemble(&source).expect("assemble").bytes
}

/// The archetypes, and why these five.
///
/// Four of them are `docs/ZOO.md` §5's, unchanged, so the two tables can be read against each
/// other. The fifth is `engulfer.mm`, which §6.2b made live after that table was taken and which
/// is the whole reason for re-running it: it is the only genome in the library whose income is
/// another cell's body rather than its own chloroplast.
fn archetypes() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("auto", asm("genomes/ancestor.mm")),
        ("scav", asm("genomes/scavenger.mm")),
        ("hunt", asm("genomes/sentinel.mm")),
        ("filt", asm("genomes/sponge.mm")),
        ("engulf", asm("genomes/engulfer.mm")),
        // The two the slide most needs to be able to hold and never has: a heterotroph with no
        // chloroplast at all, and a hunter that sees and swims.
        ("ghoul", asm("genomes/ghoul.mm")),
        ("stalk", asm("genomes/stalker.mm")),
    ]
}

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

fn scenarios() -> Vec<std::path::PathBuf> {
    let only: Option<Vec<String>> = std::env::var("MM_ONLY")
        .ok()
        .map(|s| s.split(',').map(|t| t.trim().to_string()).collect());
    let mut out: Vec<std::path::PathBuf> = std::fs::read_dir(root("scenarios"))
        .expect("scenarios/")
        .filter_map(|e| {
            let path = e.ok()?.path();
            if path.extension().is_some_and(|x| x == "ron") {
                let stem = path.file_stem()?.to_string_lossy().to_string();
                if only.as_ref().is_none_or(|list| list.contains(&stem)) {
                    return Some(path);
                }
            }
            None
        })
        .collect();
    // Sorted, because a directory listing is not an order and hard rule 6 is about exactly this.
    out.sort();
    out
}

/// What one (scenario, arm) run produced.
struct Row {
    scenario: String,
    arm: String,
    total: u32,
    shares: Vec<u32>,
    /// Cells swallowed, and cells wounded, over the whole bout. The "did anything happen"
    /// counters — a matrix of shares cannot distinguish a predator that ate from one that
    /// merely inherited the slide.
    engulfed: u64,
    wounded: u64,
    /// Deaths per million cell-ticks over the second half.
    turnover: u64,
}

#[test]
#[ignore = "a probe; run it on purpose"]
fn the_regime_matrix() {
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(10_000);
    let founders: u32 =
        std::env::var("MM_FOUNDERS").ok().and_then(|s| s.parse().ok()).unwrap_or(8);
    let arms: Vec<String> = std::env::var("MM_ARMS")
        .unwrap_or_else(|_| ",rival_light".to_string())
        .split(',')
        .map(|s| s.trim().to_string())
        .collect();

    let lib = library();
    let kinds = archetypes();
    let mut rows: Vec<Row> = Vec::new();

    for path in scenarios() {
        let stem = path.file_stem().expect("stem").to_string_lossy().to_string();
        let text = std::fs::read_to_string(&path).expect("scenario");
        for arm in &arms {
            let override_with = if arm.is_empty() { None } else { Some(arm.as_str()) };
            let scenario = match lib.load_scenario_as(&text, override_with) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("{stem} [{arm}]: {e}");
                    continue;
                }
            };
            let mut world = match World::new(scenario) {
                Ok(w) => w,
                Err(e) => {
                    eprintln!("{stem} [{arm}]: {e}");
                    continue;
                }
            };

            // One cohort per archetype, placed as one act. `place_community` is the front ends'
            // own path — see `seed_into` in `mm-app` — so this measures the slide a person
            // would actually be looking at.
            let members: Vec<(&str, &[u8], u32)> =
                kinds.iter().map(|(n, g)| (*n, g.as_slice(), founders)).collect();
            let cohorts: Vec<Cohort> = world.place_community(&members, Placement::Spread);

            let (mut engulfed, mut wounded) = (0u64, 0u64);
            // Turnover over the second half, once the slide has settled: deaths per million
            // cell-ticks. A settled slide that never turns over is a photograph (ZOO.md §10.2).
            let (mut deaths, mut cell_ticks) = (0u64, 0u64);
            for t in 0..ticks {
                world.run(1);
                // Accumulated per tick: `World::report` is the last tick's counters, and
                // diffing it across a window measures one tick of it.
                let r = world.report();
                engulfed += u64::from(r.ecology.engulfed) + u64::from(r.ecology.captured);
                wounded += u64::from(r.ecology.wounded);
                if t >= ticks / 2 {
                    deaths += u64::from(r.biology.deaths);
                    cell_ticks += u64::from(r.population);
                }
            }
            let turnover = if cell_ticks == 0 { 0 } else { deaths * 1_000_000 / cell_ticks };

            let census = world.census(&cohorts);
            let shares = kinds
                .iter()
                .map(|(n, _)| {
                    census.cohort(n).map_or(0, |c| c.share(census.total))
                })
                .collect();
            eprintln!(
                "{stem:<24} [{arm:<11}] {} cells, {engulfed} swallowed, {wounded} wounded",
                census.total
            );
            rows.push(Row {
                scenario: stem.clone(),
                arm: arm.clone(),
                total: census.total,
                shares,
                engulfed,
                wounded,
                turnover,
            });
        }
    }

    // The table, and then the two summaries that are the actual output: who wins where, and
    // how many worlds have a winner that is not the autotroph.
    eprintln!("\n{ticks} ticks, {founders} founders per archetype\n");
    let names: Vec<&str> = kinds.iter().map(|(n, _)| *n).collect();
    eprint!("{:<24} {:<12} {:>7}", "scenario", "arm", "cells");
    for n in &names {
        eprint!(" {n:>7}");
    }
    eprintln!("  {:>9} {:>8} {:>8}", "eaten", "wounded", "turnover");
    for r in &rows {
        eprint!("{:<24} {:<12} {:>7}", r.scenario, r.arm, r.total);
        for s in &r.shares {
            eprint!(" {s:>6}‰");
        }
        eprintln!("  {:>9} {:>8} {:>8}", r.engulfed, r.wounded, r.turnover);
    }

    for arm in &arms {
        let mut wins = vec![0u32; names.len()];
        let mut monocultures = 0u32;
        let mut live = 0u32;
        for r in rows.iter().filter(|r| &r.arm == arm) {
            if r.total == 0 {
                continue;
            }
            live += 1;
            if let Some((k, _)) = r.shares.iter().enumerate().max_by_key(|(_, s)| **s) {
                wins[k] += 1;
            }
            if r.shares.iter().any(|s| *s >= 950) {
                monocultures += 1;
            }
        }
        let label = if arm.is_empty() { "scenario's own" } else { arm };
        let tally: Vec<String> =
            names.iter().zip(&wins).map(|(n, w)| format!("{n} {w}")).collect();
        eprintln!(
            "\nworlds won, {label}: {}  ({monocultures} of {live} are ≥950‰ monocultures)",
            tally.join("  ")
        );
    }
}
