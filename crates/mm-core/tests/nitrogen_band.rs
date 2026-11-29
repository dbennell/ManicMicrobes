//! Is there a nitrogen level at which fixing it beats not bothering?
//!
//! `scenarios/the_nitrogen_desert.ron` is built on the one candidate `docs/ZOO.md` §9 names that
//! is actually available — removing *fixed* nitrogen, which exactly one organelle can replace —
//! and its own header says the level was reasoned rather than swept. This is the sweep.
//!
//! The trap it has to find a way through is that **a diazosome costs `nitrogen_trace(1391)`, the
//! largest nitrogen requirement in the catalogue**, so the fixer costs more of the thing it fixes
//! than a mitochondrion (773) or a chloroplast (1082) does. A level that starves an ancestor may
//! therefore also be a level at which nothing can raise the organelle that would end the
//! shortage. Nitrogen does drift — `diffusion: Q10_ONE / 8`, "the one of the three that comes to
//! you" — so a cell can accumulate from a lean square over many ticks, which is what might make a
//! band exist at all.
//!
//! Reported as **dissolved** nitrogen, not `World::total_matter`: that sums every compartment and
//! is constant by construction, which has already misled this investigation twice.
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test nitrogen_band -- --ignored --nocapture
//! ```

use mm_core::scenario::Seeding;
use mm_core::{Placement, Scenario, World};

fn root(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

fn asm(genome: &str) -> Vec<u8> {
    let source = std::fs::read_to_string(root(genome)).expect("genome");
    mm_asm::assemble(&source).expect("assemble").bytes
}

const NITROGEN: usize = 5;

#[test]
#[ignore = "a probe; run it on purpose"]
fn where_does_fixing_start_to_pay() {
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(30_000);

    eprintln!("\nthe nitrogen desert, fixed nitrogen swept; {ticks} ticks\n");
    eprintln!(
        "{:>9} {:>7} {:>8} {:>8} {:>9} {:>10}",
        "N/square", "cells", "fixer", "ancestor", "N left", "diazosomes"
    );
    for level in [6144i32, 3072, 1536, 768, 384, 192, 96] {
        let text = std::fs::read_to_string(root("scenarios/the_nitrogen_desert.ron"))
            .expect("scenario");
        let mut scenario = Scenario::from_ron(&text).expect("parse");
        for s in &mut scenario.seeding {
            if let Seeding::Uniform { chemical, per_square } = s {
                if *chemical == NITROGEN {
                    *per_square = level;
                }
            }
        }
        let mut world = World::new(scenario).expect("world");
        let cohorts = world.place_community(
            &[("fixer", &asm("genomes/fixer.mm"), 16), ("auto", &asm("genomes/ancestor.mm"), 16)],
            Placement::Spread,
        );
        let start = world.substrate().total_chem()[NITROGEN];
        world.run(ticks);

        let census = world.census(&cohorts);
        let n = |k: &str| census.cohort(k).map_or(0, |c| c.cells);
        let left = world.substrate().total_chem()[NITROGEN];
        // The organelle the whole world is about. Counted directly, because a lineage label says
        // who a cell descends from and not what it went on to build.
        let dia = world
            .cells()
            .iter()
            .filter(|i| {
                world.cells().slots(*i).iter().any(|o| {
                    o.is_present() && o.kind == mm_core::OrganelleType::Diazosome
                })
            })
            .count();
        eprintln!(
            "{:>9} {:>7} {:>8} {:>8} {:>8}‰ {:>10}",
            level,
            census.total,
            n("fixer"),
            n("auto"),
            if start == 0 { 0 } else { left * 1000 / start },
            dia,
        );
    }
    eprintln!("\n  a diazosome at param 24 costs about 1,521 Q10 of nitrogen — 1.5 whole units");
}
