//! Is any mineral actually limiting the population, or is carbon still the only thing that is?
//!
//! `docs/CHEMISTRY.md` §6 established that the soup seeds carbon two orders of magnitude above
//! the knee, and `tests/lean_slide.rs` established what that costs: the slide fills on *area*
//! with 3% of its carbon in bodies, every cell reads four times the division gate, and nothing
//! can divide or invade. The obvious lever — seed less carbon — works and has a price, because
//! carbon is both the building material and the thing that sets body size: at 1/64 the slide
//! unjams and every cell shrinks to mass 12 (`tests/why_cells_shrink.rs`).
//!
//! **A separate scarce ingredient would decouple those two knobs**: something required to build
//! but not the bulk of a body would cap the number of cells while leaving carbon free to set how
//! big each one is. The chemical table was written for exactly that and says so — phosphorus
//! "does not move at all ... which is why it is so often the ultimate limiting nutrient" — it is
//! seeded at 4 units a square against carbon's 400, it has no source and no decay path, and
//! `OrganelleSpec::build_trace` charges the nucleus 58 of it.
//!
//! So the mechanism exists. What is unmeasured is whether it *binds*. A requirement is only a
//! limit if the supply runs out, and the only reading anybody has quoted for it comes from
//! `World::total_matter`, which sums every compartment and is therefore constant by
//! construction — it says nothing about how much is left in the water. This measures the water.
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test mineral_limit -- --ignored --nocapture
//! ```

use mm_core::{Placement, Scenario, World};

fn root(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

fn asm(genome: &str) -> Vec<u8> {
    let source = std::fs::read_to_string(root(genome)).expect("genome");
    mm_asm::assemble(&source).expect("assemble").bytes
}

const CARBON: usize = 4;
const NITROGEN: usize = 5;
const PHOSPHORUS: usize = 6;
const SILICON: usize = 7;

#[test]
#[ignore = "a probe; run it on purpose"]
fn what_the_water_still_holds() {
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(30_000);
    let every: u64 = std::env::var("MM_EVERY").ok().and_then(|s| s.parse().ok()).unwrap_or(3_000);

    let text = std::fs::read_to_string(root("scenarios/soup.ron")).expect("scenario");
    let scenario = Scenario::from_ron(&text).expect("parse");
    let mut world = World::new(scenario).expect("world");
    world.place_community(&[("auto", &asm("genomes/ancestor.mm"), 24)], Placement::Spread);

    // What the water held before anything was alive in it, so every later reading can be a
    // share of its own starting point rather than a number needing a slide size to interpret.
    let start = world.substrate().total_chem();

    eprintln!("\nsoup: what fraction of each dissolved pool is left in the water\n");
    eprintln!(
        "{:>7} {:>7} {:>9} {:>9} {:>9} {:>9} {:>10}",
        "tick", "cells", "carbon", "nitrogen", "phosph", "silicon", "no nucleus"
    );
    for step in 0..=(ticks / every) {
        if step > 0 {
            world.run(every);
        }
        let now = world.substrate().total_chem();
        let share = |c: usize| {
            if start[c] == 0 {
                0
            } else {
                now[c] * 1000 / start[c]
            }
        };
        // A cell with no nucleus is the tell for phosphorus biting: the nucleus is the only
        // thing that takes any, so a slide that has run out grows cells that cannot carry a
        // genome rather than cells that stop dividing.
        let bare = world
            .cells()
            .iter()
            .filter(|i| {
                !world.cells().slots(*i).iter().any(|o| {
                    o.is_present() && o.kind == mm_core::OrganelleType::Nucleus
                })
            })
            .count();
        eprintln!(
            "{:>7} {:>7} {:>8}‰ {:>8}‰ {:>8}‰ {:>8}‰ {:>10}",
            step * every,
            world.cells().len(),
            share(CARBON),
            share(NITROGEN),
            share(PHOSPHORUS),
            share(SILICON),
            bare,
        );
    }
    eprintln!(
        "\n  seeded per square: carbon {}, nitrogen {}, phosphorus {}, silicon {}  (Q10)",
        start[CARBON] / 4096,
        start[NITROGEN] / 4096,
        start[PHOSPHORUS] / 4096,
        start[SILICON] / 4096
    );
}
