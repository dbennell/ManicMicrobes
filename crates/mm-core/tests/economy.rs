//! Economies are published and never move. A foundation test: see `CLAUDE.md`, "Economy versions".
//!
//! The defaults are the latest economy and are *meant* to move — but only by publishing a new
//! one, which records in `mm_core::economy::HISTORY` what every changed parameter used to be.
//! Change a default without that record and every older economy silently changes with it, every
//! mechanism test pinned to `REFERENCE` is measuring something new, and every archived run stops
//! meaning what it meant. The fingerprints below are what catch it.

use mm_core::economy::{self, ECONOMY_VERSION, REFERENCE};
use mm_core::ruleset::{Rules, RulesetLibrary};
use mm_core::Scenario;

fn published_path(v: u16) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("economies/{v}.ron"))
}

/// Every parameter economy `v` was published with, by dotted path.
fn published(v: u16) -> Option<std::collections::BTreeMap<String, ron::Value>> {
    let text = std::fs::read_to_string(published_path(v)).ok()?;
    Some(ron::from_str(&text).expect("a published economy parses"))
}

#[test]
fn a_published_economy_never_moves() {
    for v in 1..=ECONOMY_VERSION {
        let Some(dump) = published(v) else {
            panic!(
                "economy {v} has no economies/{v}.ron. Publishing an economy writes one: \
                 cargo test --release -p mm-core --test economy -- --ignored publish"
            );
        };
        let rules = economy::rules(v).expect("a published economy exists");
        let mut moved = Vec::new();
        for (path, value) in &dump {
            let then = mm_core::params::Value::from_ron(value);
            let now = mm_core::params::get(&rules, path);
            if then != now {
                moved.push(format!("  {path}: published {then:?}, now {now:?}"));
            }
        }
        assert!(
            moved.is_empty(),
            "economy {v} has moved since it was published:\n{}\n\nA default was changed without \
             being recorded. If this is a rebalance, it is a new economy: add one `HISTORY` entry \
             per parameter that moved, carrying the value it had before, bump `ECONOMY_VERSION`, \
             and publish. If a parameter was *renamed*, the dump says what it was called then; \
             record the rename here rather than editing a published file.",
            moved.join("\n")
        );
    }
    assert!(
        published(ECONOMY_VERSION + 1).is_none(),
        "economies/{}.ron exists for an economy this engine does not have",
        ECONOMY_VERSION + 1
    );
}

/// Writes `economies/N.ron` for the latest economy, if it is not there yet. Never overwrites: a
/// published economy is not edited.
#[test]
#[ignore = "publishing: run once, when bumping ECONOMY_VERSION"]
fn publish() {
    let path = published_path(ECONOMY_VERSION);
    if path.exists() {
        println!("economy {ECONOMY_VERSION} is already published at {}", path.display());
        return;
    }
    let rules = economy::rules(ECONOMY_VERSION).expect("latest");
    let header = format!(
        "// Economy {ECONOMY_VERSION}, as published. Every parameter, by dotted path.\n\
         // Never edited: `tests/economy.rs` holds the engine to every line of it.\n"
    );
    std::fs::write(&path, header + &economy::dump(&rules)).expect("write");
    println!("published economy {ECONOMY_VERSION} to {}", path.display());
}

#[test]
fn the_reference_economy_is_published() {
    assert!(REFERENCE >= 1 && REFERENCE <= ECONOMY_VERSION);
    assert_eq!(economy::reference(), economy::rules(REFERENCE).unwrap());
    assert_eq!(Scenario::reference().economy, REFERENCE);
    assert_eq!(Rules::of(&Scenario::reference()), economy::reference());
}

#[test]
fn a_recipe_that_names_no_economy_means_the_latest() {
    let s = Scenario::from_ron("(name: \"bare\")").unwrap();
    assert_eq!(s.economy, ECONOMY_VERSION);
    assert_eq!(Rules::of(&s), Rules::default());
}

#[test]
fn a_recipe_reads_what_it_leaves_out_from_the_economy_it_names() {
    for v in 1..=ECONOMY_VERSION {
        let s = Scenario::from_ron(&format!("(name: \"old\", economy: {v})")).unwrap();
        assert_eq!(s.economy, v);
        assert_eq!(Rules::of(&s), economy::rules(v).unwrap(), "economy {v}");
    }
}

#[test]
fn what_a_recipe_says_beats_its_economy() {
    for v in 1..=ECONOMY_VERSION {
        let text = format!(
            "(name: \"x\", economy: {v}, biology: (division_energy: 12345), \
             set: {{\"biology.ecology.spike_damage\": 77}})"
        );
        let s = Scenario::from_ron(&text).unwrap();
        assert_eq!(s.biology.division_energy, 12345);
        assert_eq!(s.biology.ecology.spike_damage, 77);
        let mut expect = economy::rules(v).unwrap();
        expect.biology.division_energy = 12345;
        expect.biology.ecology.spike_damage = 77;
        assert_eq!(Rules::of(&s), expect);
    }
}

#[test]
fn a_caller_can_read_any_file_under_the_reference() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scenarios/the_marbles.ron"
    ))
    .unwrap();
    let latest = Scenario::from_ron(&text).unwrap();
    let pinned = Scenario::from_ron_under(&text, Some(REFERENCE)).unwrap();
    assert_eq!(pinned.economy, REFERENCE);
    // The world is the file's, whichever economy it is read under.
    assert_eq!(pinned.width, latest.width);
    assert_eq!(pinned.inhabitants, latest.inhabitants);
    // And so is everything it changes: those are the parameters where the two agree with each
    // other and not necessarily with either economy.
    let diff = mm_core::params::diff(&Rules::default(), &Rules::of(&latest));
    for (path, value) in diff {
        assert_eq!(mm_core::params::get(&Rules::of(&pinned), &path), Some(value), "{path}");
    }
}

#[test]
fn a_record_keeps_its_economy_through_a_round_trip() {
    for v in 1..=ECONOMY_VERSION {
        let mut s = Scenario::reference();
        s.economy = v;
        economy::rules(v).unwrap().apply_to(&mut s);
        let back = Scenario::from_ron(&s.to_ron().unwrap()).unwrap();
        assert_eq!(back, s, "economy {v}");
    }
}

#[test]
fn a_record_from_before_economies_is_read_as_economy_one() {
    // What a snapshot written before this field existed looks like: every parameter of its day
    // spelled out, the ISA stamp, and no economy.
    let mut old = Scenario::reference();
    old.economy = 1;
    economy::rules(1).unwrap().apply_to(&mut old);
    let text = old.to_ron().unwrap();
    let unstamped: String = text
        .lines()
        .filter(|l| !l.trim_start().starts_with("economy:"))
        .collect::<Vec<_>>()
        .join("\n");
    assert_ne!(unstamped, text, "the record was not stamped in the first place");
    let back = Scenario::from_ron(&unstamped).unwrap();
    assert_eq!(back.economy, 1);
    assert_eq!(Rules::of(&back), economy::rules(1).unwrap());
}

#[test]
fn an_economy_this_engine_does_not_have_is_refused() {
    for v in [0, ECONOMY_VERSION + 1] {
        // Zero is what an unstamped field parses to, so it is only reachable by being asked for.
        let err = Scenario::from_ron_under("(name: \"x\")", Some(v));
        assert!(err.is_err(), "economy {v} was accepted");
    }
    assert!(Scenario::from_ron(&format!("(economy: {})", ECONOMY_VERSION + 1)).is_err());
}

#[test]
fn a_ruleset_is_read_over_the_economy_the_scenario_names() {
    let mut lib = RulesetLibrary::new();
    lib.insert(
        "nudge",
        "(name: \"nudge\", set: {\"biology.ecology.spike_damage\": 99})",
    )
    .unwrap();
    for v in 1..=ECONOMY_VERSION {
        let s = lib
            .load_scenario(&format!("(name: \"x\", economy: {v}, ruleset: \"nudge\")"))
            .unwrap();
        let mut expect = economy::rules(v).unwrap();
        expect.biology.ecology.spike_damage = 99;
        assert_eq!(Rules::of(&s), expect, "economy {v}");

        let pinned = lib
            .load_scenario_under("(name: \"x\", ruleset: \"nudge\")", v)
            .unwrap();
        assert_eq!(Rules::of(&pinned), expect, "economy {v}, asked for");
    }
}

#[test]
fn a_sparse_file_says_its_economy_only_when_it_is_not_the_latest() {
    let base = Scenario::default();
    let latest = Scenario::default().to_ron_sparse(&base).unwrap();
    assert!(!latest.contains("economy"), "{latest}");
    if ECONOMY_VERSION > 1 {
        let mut old = Scenario::default();
        old.economy = 1;
        economy::rules(1).unwrap().apply_to(&mut old);
        let text = old.to_ron_sparse(&base).unwrap();
        assert!(text.contains("economy: 1"), "{text}");
    }
}

#[test]
fn an_old_economys_world_saves_as_a_short_file_and_comes_back_the_same() {
    let lib = RulesetLibrary::new();
    for v in 1..=ECONOMY_VERSION {
        let mut world = Scenario::default().rebased(v);
        world.biology.division_energy = 12_345;
        let base = lib.baseline_under("", v).unwrap();
        let text = world.to_ron_sparse(&base).unwrap();
        // Written against its own economy, the file says what the world changes and no more.
        assert!(
            text.contains("biology.division_energy") && text.matches(": ").count() < 12,
            "economy {v}:\n{text}"
        );
        let back = lib.load_scenario(&text).unwrap();
        assert_eq!(back.economy, v);
        assert_eq!(Rules::of(&back), Rules::of(&world), "economy {v}");
    }
}
