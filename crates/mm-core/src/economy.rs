//! Economy versions: the rules a world's numbers came from, named so that a rebalance is an event.
//!
//! # Why this exists
//!
//! For most of this project's life a rate was a constant in a `Default` impl, every test ran on
//! whatever that constant happened to be, and so every test was a vote against changing it. A
//! mechanism landed defaulted to zero "so every earlier measurement is unchanged" sixteen times,
//! each was measured on its own, each was found to hurt on its own, and the slide stayed a
//! monoculture of plants. `docs/ZOO.md` §1 is the account.
//!
//! The fix is the one the ISA already uses for genomes: **number the rule sets**. An economy is
//! a complete [`Rules`], it has a version, and a published version never changes. Then:
//!
//! * **Mechanism tests pin [`REFERENCE`]**, through the `reference()` constructors, and so do not
//!   care what the defaults are. A mechanism is tested against numbers that cannot move under it.
//! * **The defaults are the latest economy** and are free to move — but only by publishing a new
//!   version, which means recording here what each changed parameter used to be. A default moved
//!   without that record silently rewrites every older economy, and the published dumps in
//!   `crates/mm-core/economies/` refuse it (`tests/economy.rs`).
//! * **Balance is re-measured, not defended.** A new economy is expected to move ecological
//!   outcomes; that is the point of making one. What it must not move is a foundation (totality,
//!   conservation, determinism, round-trip) or a mechanism measured against [`REFERENCE`].
//!
//! # How an economy is stored
//!
//! The struct `Default` impls hold the latest economy, so the code reads as the engine actually
//! runs. Older ones are reconstructed by walking [`HISTORY`] backwards: each entry is *(the
//! version that changed it, the dotted path, the value it had before)*, in the same dotted-path
//! vocabulary a ruleset uses. An economy is therefore exactly as long as the list of things it
//! changed, and reading one is reading a diff.
//!
//! # Where a world gets its economy
//!
//! [`crate::Scenario::economy`] stamps it, and the base layer a scenario's rules are resolved
//! over is that economy rather than the bare defaults — so a recipe that says `economy: 1` means
//! economy 1 with its own changes on top, whatever the defaults have become since.

use crate::params::{self, Value};
use crate::ruleset::Rules;
use crate::state_hash::StateHasher;

/// The latest economy, and the one [`Rules::default`] is.
pub const ECONOMY_VERSION: u16 = 5;

/// The economy mechanism tests are written against.
///
/// Frozen on purpose. A mechanism test asserts that a mechanism does what it says under *some*
/// fixed set of numbers; pinning those numbers here is what lets the defaults move without a
/// thousand tests voting against it. Moving this is a deliberate re-baselining of the mechanism
/// suite, done in its own commit, never a way to make a failing test pass.
pub const REFERENCE: u16 = 1;

/// What each economy changed, as the value it replaced: `(version, path, previous value)`.
///
/// Newest last. To publish economy *n*: change the defaults, add one entry per parameter that
/// moved carrying the value it had in *n − 1*, bump [`ECONOMY_VERSION`], and write
/// `economies/n.ron` with `cargo test --release -p mm-core --test economy -- --ignored publish`.
/// The older dumps must keep holding — if one does not, a default moved that this table does not
/// record.
///
/// **A parameter added after an economy was published** is not in its dump, and so is not checked
/// against it. Its value in that economy must be the one that reproduces how the engine behaved
/// before it existed — usually zero, "off" — and if the latest economy has it at anything else,
/// that is a change, and it goes in this table like any other.
pub const HISTORY: &[(u16, &str, Value)] = &[
    // Economy 2: a kill is a meal, a pinned cell can be swallowed, a founder is what its genome
    // makes it, a mitochondrion has room only food can fill, and a jam costs the jammed.
    // `docs/ECONOMY.md` §20 is the measurement.
    (2, "biology.ecology.kill_feeds_killer", Value::Bool(false)),
    (2, "biology.ecology.engulf_crowd_relief", Value::Int(0)),
    (2, "biology.ecology.engulf_ratio_floor", Value::Int(2048)),
    (2, "biology.ecology.crowding_damage", Value::Int(0)),
    (2, "biology.founder_chloroplast", Value::Int(60)),
    (2, "biology.metabolism.rates.throughput_per_param", Value::Int(32)),
    // Economy 3: a jam costs the jammed four times what it did. `docs/ECONOMY.md` §22.
    (3, "biology.ecology.crowding_damage", Value::Int(16)),
    // Economy 4: every cell dies of old age at 40,000 ticks. `docs/ECONOMY.md` §22.
    (4, "biology.metabolism.rates.lifespan", Value::Int(0)),
    // Economy 5: a plant is limited by the light on its area. `docs/ECONOMY.md` §22.6.
    (5, "biology.metabolism.rates.light_per_area", Value::Int(0)),
];

/// The rules of economy `version`, or `None` for a version this engine does not have.
#[must_use]
pub fn rules(version: u16) -> Option<Rules> {
    if version == 0 || version > ECONOMY_VERSION {
        return None;
    }
    let mut r = Rules::default();
    for (changed_in, path, before) in HISTORY.iter().rev() {
        if *changed_in > version {
            r = params::set(&r, path, *before)?;
        }
    }
    Some(r)
}

/// The rules of [`REFERENCE`], which always exist.
#[must_use]
pub fn reference() -> Rules {
    rules(REFERENCE).unwrap_or_default()
}

/// A stable fingerprint of a complete rule set: every parameter, by dotted path, in order.
///
/// Walks the same enumeration the parameter editor and the state-hash guard use, so a field that
/// exists anywhere in [`Rules`] is in it. Changes when a parameter is *added*, which is why the
/// published economies are pinned as dumps rather than as fingerprints; this is for telling two
/// rule sets apart at a glance.
#[must_use]
pub fn fingerprint(rules: &Rules) -> u64 {
    let mut h = StateHasher::new();
    for (path, value) in params::fields(rules) {
        h.bytes(path.as_bytes());
        match value {
            Value::Int(v) => h.u64(v as u64),
            Value::Bool(b) => h.u64(u64::from(b) | 0x100),
        }
    }
    h.finish()
}

/// Every parameter of a rule set, one `"path": value,` to a line, as a RON map.
///
/// The form `economies/*.ron` is published in: readable, diffable, and exactly the vocabulary a
/// ruleset's `set` block speaks, so a line can be lifted out of one and into the other.
#[must_use]
pub fn dump(rules: &Rules) -> String {
    let mut out = String::from("{\n");
    for (path, value) in params::fields(rules) {
        let v = match value {
            Value::Int(v) => v.to_string(),
            Value::Bool(b) => b.to_string(),
        };
        out.push_str(&format!("    {path:?}: {v},\n"));
    }
    out.push_str("}\n");
    out
}

impl crate::biology::BiologyConfig {
    /// The biology of [`REFERENCE`]. What a mechanism test builds a world from.
    #[must_use]
    pub fn reference() -> Self {
        reference().biology
    }
}

impl crate::metabolism::MetabolicRates {
    /// The rates of [`REFERENCE`].
    #[must_use]
    pub fn reference() -> Self {
        reference().biology.metabolism.rates
    }
}

impl crate::ecology::EcologyConfig {
    /// The ecology of [`REFERENCE`].
    #[must_use]
    pub fn reference() -> Self {
        reference().biology.ecology
    }
}

impl crate::organelle::OrganelleCatalogue {
    /// The catalogue of [`REFERENCE`].
    #[must_use]
    pub fn reference() -> Self {
        reference().biology.metabolism.catalogue
    }
}

impl crate::mutation::MutationRates {
    /// The mutation rates of [`REFERENCE`].
    #[must_use]
    pub fn reference() -> Self {
        reference().biology.mutation
    }
}

impl crate::junction::JunctionConfig {
    /// The junction costs of [`REFERENCE`].
    #[must_use]
    pub fn reference() -> Self {
        reference().biology.junctions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_latest_economy_is_the_defaults() {
        assert_eq!(rules(ECONOMY_VERSION), Some(Rules::default()));
    }

    #[test]
    fn there_is_no_economy_zero_and_none_from_the_future() {
        assert!(rules(0).is_none());
        assert!(rules(ECONOMY_VERSION + 1).is_none());
    }

    #[test]
    fn every_recorded_change_names_a_parameter_and_changes_it() {
        for (v, path, before) in HISTORY {
            assert!(*v >= 2 && *v <= ECONOMY_VERSION, "{path}: economy {v} is not one of ours");
            let now = rules(*v).and_then(|r| params::get(&r, path));
            assert!(now.is_some(), "{path} names no parameter");
            let then = rules(*v - 1).and_then(|r| params::get(&r, path));
            assert_eq!(then, Some(*before), "{path} in economy {}", v - 1);
            assert_ne!(then, now, "{path}: economy {v} records a change that changed nothing");
        }
    }
}
