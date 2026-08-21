//! Does `stalker.mm` hunt if its steering is given a gain?
//!
//! `docs/ECONOMY.md` §14.8 fixed the two wrong constants in `drifter.mm` and deliberately left
//! this one alone, saying so: *"`stalker.mm`'s `#hunt` writes the metabolic-glow gradient straight
//! to `control[0]` rather than a literal, so it is a proportional controller and its 144 `Q10` on
//! a flat slide is the signal being small rather than a ceiling being hit. Whether it wants a
//! gain is a separate question from this one, and it is unmeasured."* This measures it.
//!
//! The gene is four instructions per axis and the fault is visible in them: `OGET` the gradient,
//! `OSET` it onto the cilium. A control input is a `Q10` fraction of 1,024, and a gradient read
//! across six squares of ordinary slide is two orders of magnitude under that — so the cilia run
//! at a few per cent of throttle and the cell barely moves. `drifter.mm` had exactly this shape
//! of bug and §14.8's fix was `ONE / IMM 10 / SHL`; the difference here is that a stalker's input
//! is a *signed gradient* and must stay signed, so the gain is a shift on the reading rather than
//! a literal.
//!
//! What this does **not** address, and what to look at if the gain is not enough: the signature is
//! still "a homing sense and not a searching one" (`docs/ZOO.md` §6.3), so a stalker with no prey
//! inside its six-square reach reads zero and sits still however hard it could push. That wants a
//! run-and-tumble, which `RAND` and the across-tick registers make expressible and which no genome
//! in `genomes/` does.
//!
//! Ignored — a probe, run it on purpose:
//!
//! ```text
//! cargo test --release -p mm-core --test stalker_gain -- --ignored --nocapture
//! ```

use mm_core::census::{root_of, Cohort};
use mm_core::fixed::Q10_ONE;
use mm_core::{Placement, Scenario, World};

fn root(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)
}

fn asm(genome: &str) -> Vec<u8> {
    let source = std::fs::read_to_string(root(genome)).expect("genome");
    mm_asm::assemble(&source).expect("assemble").bytes
}

/// `stalker.mm` with `shift` doublings of gain on both steering axes.
///
/// The reading is pushed, shifted left, and only then written to the throttle. Shifting is
/// saturating like every arithmetic opcode here, so a strong gradient pins the cilium at full
/// power and a weak one still scales — which is what keeps it a proportional controller rather
/// than turning it into a switch.
fn geared(shift: u8) -> Vec<u8> {
    let source = std::fs::read_to_string(root("genomes/stalker.mm")).expect("genome");
    if shift == 0 {
        return mm_asm::assemble(&source).expect("assemble").bytes;
    }
    let stock = "        IMM     7               ; metabolic glow, gradient along x\n\
                 \x20       IMM     4\n\
                 \x20       OGET\n\
                 \x20       ZERO                    ; control 0 — signed power\n\
                 \x20       IMM     6\n\
                 \x20       OSET\n\
                 \x20       IMM     8               ; gradient along y\n\
                 \x20       IMM     4\n\
                 \x20       OGET\n\
                 \x20       ZERO\n\
                 \x20       IMM     8\n\
                 \x20       OSET\n";
    assert!(source.contains(stock), "stalker.mm's #hunt gene has moved");
    let geared = format!(
        "        IMM     7\n\
         \x20       IMM     4\n\
         \x20       OGET\n\
         \x20       IMM     {shift}\n\
         \x20       SHL\n\
         \x20       ZERO\n\
         \x20       IMM     6\n\
         \x20       OSET\n\
         \x20       IMM     8\n\
         \x20       IMM     4\n\
         \x20       OGET\n\
         \x20       IMM     {shift}\n\
         \x20       SHL\n\
         \x20       ZERO\n\
         \x20       IMM     8\n\
         \x20       OSET\n"
    );
    mm_asm::assemble(&source.replace(stock, &geared)).expect("assemble").bytes
}

fn spread(world: &World, cohorts: &[Cohort], label: &str) -> (u32, i32) {
    let census = world.census(cohorts);
    let Some(r) = census.cohort(label) else { return (0, 0) };
    if r.cells == 0 {
        return (0, 0);
    }
    let want = r.root;
    let mut mass: Vec<i32> = world
        .cells()
        .iter()
        .filter(|i| root_of(world.archive(), world.cells().species[*i]) == want)
        .map(|i| world.cells().mass[i] / Q10_ONE)
        .collect();
    mass.sort_unstable();
    (r.cells, mass[(mass.len() - 1) / 2])
}

#[test]
#[ignore = "a probe; run it on purpose"]
fn what_a_gain_buys_a_stalker() {
    let settle: u64 = std::env::var("MM_SETTLE").ok().and_then(|s| s.parse().ok()).unwrap_or(4_000);
    let ticks: u64 = std::env::var("MM_TICKS").ok().and_then(|s| s.parse().ok()).unwrap_or(30_000);

    eprintln!("\nstalker introduced into settled ancestors at t={settle}, then {ticks} ticks\n");
    eprintln!(
        "{:>6} {:>8} {:>9} {:>8} {:>9} {:>10} {:>10}",
        "gain", "prey", "prey p50", "stalker", "st. p50", "wounds", "scavenged"
    );
    for shift in [0u8, 2, 4, 6] {
        let scenario = Scenario::from_ron(
            &std::fs::read_to_string(root("scenarios/predator_introduction.ron")).expect("scenario"),
        )
        .expect("parse");
        let mut world = World::new(scenario).expect("world");
        let mut cohorts =
            world.place_community(&[("prey", &asm("genomes/ancestor.mm"), 24)], Placement::Spread);
        world.run(settle);
        let mut later = world.place_community(&[("stalk", &geared(shift), 12)], Placement::Spread);
        cohorts.append(&mut later);

        let (mut wounds, mut scavenged) = (0u64, 0i64);
        for _ in 0..ticks {
            world.run(1);
            wounds += u64::from(world.report().ecology.wounded);
            scavenged += world.report().ecology.scavenged;
        }
        let (pn, pm) = spread(&world, &cohorts, "prey");
        let (sn, sm) = spread(&world, &cohorts, "stalk");
        eprintln!(
            "{:>6} {:>8} {:>9} {:>8} {:>9} {:>10} {:>10}",
            if shift == 0 { "stock".to_string() } else { format!("x{}", 1 << shift) },
            pn,
            pm,
            sn,
            sm,
            wounds,
            scavenged / i64::from(Q10_ONE),
        );
    }
}
