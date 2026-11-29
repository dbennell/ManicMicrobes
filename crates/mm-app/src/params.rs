//! What the parameter editor draws (M10.2).
//!
//! [`mm_core::params`] answers "what parameters are there and how do I change one" generically,
//! through the serialised form, so no code here has to know a field exists for it to be
//! editable. This module answers the questions that generic traversal cannot: what to *call*
//! each one, which group it belongs in, and what its number means.
//!
//! # On the notes
//!
//! They are condensed from the doc comments on the structs themselves, which are better than
//! anything that would be written here from scratch. That is a duplication and it can drift.
//! Rust has no way to read a doc comment at runtime without a proc macro or a build script,
//! and neither is worth carrying for hover text — but [`every_parameter_has_a_description`]
//! at least guarantees that a *new* parameter cannot appear without somebody writing one.

use mm_core::params::Value;

/// Which tab a parameter appears under.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    Division,
    Mutation,
    Metabolism,
    Chemistry,
    Junctions,
    Ecology,
}

impl Group {
    pub const ALL: [Group; 6] = [
        Group::Division,
        Group::Mutation,
        Group::Metabolism,
        Group::Chemistry,
        Group::Junctions,
        Group::Ecology,
    ];

    #[must_use]
    pub fn title(self) -> &'static str {
        match self {
            Group::Division => "division",
            Group::Mutation => "mutation",
            Group::Metabolism => "metabolism",
            Group::Chemistry => "chemistry",
            Group::Junctions => "junctions",
            Group::Ecology => "ecology",
        }
    }
}

/// What a parameter's number means, for the reading shown beside the raw value.
///
/// The editable field is always the raw integer, because that is what the scenario file holds
/// and what a person comparing two files will see. The reading is a courtesy: `20480` is
/// unreadable and `20.0` is obvious, but only one of them is the truth.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unit {
    /// Fixed point, 1024 = one.
    Q10,
    /// Fixed point where the whole range is a fraction: shown as a percentage.
    Fraction,
    /// Chances in the mutation scale, shown as one-in-N.
    Chance,
    /// Position fixed point, 256 = one square.
    Pos,
    /// An index into the chemical table: shown as the chemical's name.
    Chemical,
    /// A plain count.
    Count,
    /// On or off.
    Flag,
}

/// One editable parameter.
pub struct Field {
    /// The path [`mm_core::params`] knows it by, and the name the scenario file uses.
    pub path: &'static str,
    pub label: &'static str,
    pub group: Group,
    pub unit: Unit,
    pub note: &'static str,
}

impl Field {
    /// The human reading of a raw value, or `None` when the raw value is already the reading.
    #[must_use]
    pub fn reading(&self, value: Value, chemicals: &[String]) -> Option<String> {
        let v = value.as_int();
        match self.unit {
            Unit::Q10 => Some(format!("{:.2}", v as f64 / 1024.0)),
            Unit::Fraction => Some(format!("{:.1}%", v as f64 * 100.0 / 1024.0)),
            Unit::Chance if v <= 0 => Some("never".to_string()),
            // The mutation scale is chances in 2^16 per byte. One-in-N is the form a person can
            // reason about; "eighty-two" is not.
            Unit::Chance => Some(format!("1 in {}", 65_536 / v.max(1))),
            Unit::Pos => Some(format!("{:.2} squares", v as f64 / 256.0)),
            // `usize::try_from` rather than clamping to zero: a negative index is not chemical
            // zero, it is a value that names no chemical, and saying "carbon" for it would be
            // a confident lie about a field somebody has just mistyped.
            Unit::Chemical => usize::try_from(v)
                .ok()
                .and_then(|i| chemicals.get(i))
                .cloned(),
            Unit::Count | Unit::Flag => None,
        }
    }
}

/// Every parameter, in the order the editor lists them.
///
/// Grouped by what a person is trying to change rather than by which struct it lives in — the
/// organelle catalogue's chemistry sits with the metabolic rates because that is the question
/// it answers, not three levels down a path called `metabolism.catalogue.metabolism`.
pub const FIELDS: &[Field] = &[
    // --- division ---
    Field {
        path: "division_matter",
        label: "division matter",
        group: Group::Division,
        unit: Unit::Q10,
        note: "structural matter a daughter needs beyond half the parent's",
    },
    Field {
        path: "division_energy",
        label: "division energy",
        group: Group::Division,
        unit: Unit::Q10,
        note: "energy a division costs outright",
    },
    Field {
        path: "max_mass",
        label: "max mass",
        group: Group::Division,
        unit: Unit::Q10,
        note: "the largest a cell's body may get. Growth from the cytoplasm is already bounded \
               by the membrane parameter, but building organelles added mass with nothing \
               stopping it. Radius goes as the square root of mass and the neighbour index \
               sizes its search from the largest cell on the slide, so one giant multiplies the \
               collision cost for the whole population — and that is the phase that is the \
               tick. Zero switches the ceiling off",
    },
    Field {
        path: "founder_chloroplast",
        label: "founder's chloroplast",
        group: Group::Division,
        unit: Unit::Count,
        note: "the chloroplast a seeded cell is handed, as its size; zero hands none. Handing \
               every founder one made every lineage a plant whatever its genome said — a \
               predator you wrote was an autotroph carrying luggage",
    },
    Field {
        path: "split_pressure",
        label: "split pressure",
        group: Group::Division,
        unit: Unit::Q10,
        note: "how wedged a cell may be and still bud: one unit per neighbour bottomed out on \
               its core, nothing for one merely resting against it. A daughter has to go \
               somewhere, and without this a full slide went on accepting cells — matter was \
               the only ceiling, and a fixed budget of it accommodates any number of cells if \
               each is smaller, which is a field of shards. Not enclosure: a cell ringed by \
               neighbours that all have room to spread can still divide. Zero switches it off",
    },
    Field {
        path: "copy_energy_per_byte",
        label: "copy energy per byte",
        group: Group::Division,
        unit: Unit::Q10,
        note: "energy per genome byte copied at full fidelity — accuracy is not free",
    },
    Field {
        path: "structural_chemical",
        label: "structural chemical",
        group: Group::Division,
        unit: Unit::Chemical,
        note: "which chemical a body is built out of. Must match the metabolism's",
    },
    // --- mutation ---
    Field {
        path: "mutation.point",
        label: "point",
        group: Group::Mutation,
        unit: Unit::Chance,
        note: "a copied byte comes out different",
    },
    Field {
        path: "mutation.insertion",
        label: "insertion",
        group: Group::Mutation,
        unit: Unit::Chance,
        note: "a run of bytes appears",
    },
    Field {
        path: "mutation.deletion",
        label: "deletion",
        group: Group::Mutation,
        unit: Unit::Chance,
        note: "a run of bytes goes",
    },
    Field {
        path: "mutation.duplication",
        label: "duplication",
        group: Group::Mutation,
        unit: Unit::Chance,
        note: "a run of bytes is copied. The operator new genes come from, and CLAUDE.md \
               requires it to exist",
    },
    Field {
        path: "mutation.inversion",
        label: "inversion",
        group: Group::Mutation,
        unit: Unit::Chance,
        note: "a run of bytes is reversed",
    },
    Field {
        path: "mutation.translocation",
        label: "translocation",
        group: Group::Mutation,
        unit: Unit::Chance,
        note: "a run of bytes moves elsewhere",
    },
    Field {
        path: "mutation.max_segment",
        label: "max segment",
        group: Group::Mutation,
        unit: Unit::Count,
        note: "longest run a structural operator may act on, in bytes",
    },
    Field {
        path: "mutation.copy_error_max",
        label: "copy error ceiling",
        group: Group::Mutation,
        unit: Unit::Chance,
        note: "per-byte error rate at zero nucleus fidelity — what the nucleus is buying down",
    },
    // --- metabolism ---
    Field {
        path: "metabolism.rates.photosynthesis_efficiency",
        label: "photosynthesis efficiency",
        group: Group::Metabolism,
        unit: Unit::Fraction,
        note: "absorbed light that ends up banked as substrate rather than heat",
    },
    Field {
        path: "metabolism.rates.respiration_efficiency",
        label: "respiration efficiency",
        group: Group::Metabolism,
        unit: Unit::Fraction,
        note: "a substrate's latent energy a mitochondrion recovers",
    },
    Field {
        path: "metabolism.rates.reactive_fraction",
        label: "reactive fraction",
        group: Group::Metabolism,
        unit: Unit::Fraction,
        note: "respiration's exhaust that comes out as poison rather than inert. The cost of \
               breathing, and why a well-fed cell is not immortal",
    },
    Field {
        path: "metabolism.rates.throughput_per_param",
        label: "throughput per param",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "matter one unit of an organelle's size can convert per tick — every converting \
               organelle but the chloroplast",
    },
    Field {
        path: "metabolism.rates.light_per_area",
        label: "light per area",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "how much a cell can fix per unit of its own footprint in full light. A plant is \
               limited by the light that falls on it: a small cell with a big chloroplast catches \
               no more than its face admits. Zero leaves the chloroplast's size the only limit",
    },
    Field {
        path: "metabolism.rates.photosynthesis_per_param",
        label: "photosynthesis per param",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "substrate one unit of chloroplast can fix per tick in full light. Above the \
               mitochondrion's rate a lit cell is always full, light never limits it, and food \
               is worthless to it; below, a plant is limited by its light and its mitochondrion \
               has room that only eating can fill",
    },
    Field {
        path: "metabolism.rates.latent_per_substrate",
        label: "latent per substrate",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "energy per unit of substrate, when the chemical table says nothing",
    },
    Field {
        path: "metabolism.rates.fixation_inhibition",
        label: "fixation cutoff",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "interior oxidant at which a diazosome stops fixing nitrogen altogether. The one \
               antagonism that makes an anoxic corner worth living in: a cell cannot both burn \
               things and fix nitrogen, so it must choose, wall itself off, or get the matter \
               from a neighbour through a junction",
    },
    Field {
        path: "metabolism.rates.fixation_energy",
        label: "fixation cost",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "energy to unlock one unit of dinitrogen into the bioavailable pool. Deliberately \
               brutal — real fixation costs about sixteen ATP a molecule, which is why it is rare \
               and confined to specialists, and why everything else lives off nitrogen somebody \
               else fixed. Cheap enough and a diazosome is free matter; dear enough and it is \
               only worth carrying where nothing else can reach the pool",
    },
    Field {
        path: "metabolism.rates.denitrification_rate",
        label: "reversion",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "how fast bioavailable nitrogen falls back to the inert pool in water with no \
               oxidant at all. The small arrow out, against fixation's small arrow in — both are \
               dwarfed by what a death returns, which is the way round real ecosystems work. Off \
               by default: the leak is the term to tune last, once the internal loop's speed has \
               been measured",
    },
    Field {
        path: "metabolism.rates.denitrification_oxidant",
        label: "reversion cutoff",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "oxidant at which reversion has stopped completely. Denitrification is anaerobic, \
               so this is the counterpart of the fixation cutoff rather than a second knob doing \
               the same job: an anoxic pocket is both the best place to fix nitrogen and the place \
               the pool leaks from, which is a balance point instead of a ratchet",
    },
    Field {
        path: "metabolism.rates.toxicity_threshold",
        label: "toxicity threshold",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "how much of a toxin a cell tolerates before it takes damage",
    },
    Field {
        path: "ecology.far_sight.stride",
        label: "far sight stride",
        group: Group::Ecology,
        unit: Unit::Count,
        note: "squares to a block in the coarse glow lattice a photosensor reads at long range \
               (ISA 16). The resolution of the far sense: a genome asking about N blocks sees \
               `stride * N` squares for a cost that does not depend on the stride at all",
    },
    Field {
        path: "ecology.far_sight.blocks",
        label: "far sight blocks",
        group: Group::Ecology,
        unit: Unit::Count,
        note: "how many blocks out a photosensor gathers on readings 9..14. The near sense is a \
               scan whose cost grows with the square of its range, which is why it stops at six \
               squares; this is a lattice, so its cost depends on the blocks asked about and not \
               on how crowded the slide is. Zero switches the far sense off and leaves a \
               photosensor with exactly the readings it had before ISA 16",
    },
    Field {
        path: "ecology.spike_draw",
        label: "spike draw",
        group: Group::Ecology,
        unit: Unit::Q10,
        note: "fraction of a spike's damage that the attacker draws out of its victim's \
               cytoplasm. The half of wounding that was never built — `bleed_rate` puts a \
               victim's matter in the *water*, so no wound has ever fed the cell that made it. \
               Off by default: measured, it rescues none of the three spikers, because they are \
               25 to 45 per cent behind the ancestor on net income before they land a blow",
    },
    Field {
        path: "metabolism.rates.catabolism_rate",
        label: "catabolism rate",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "structural matter a wedged cell moves back out of its body into its cytoplasm — \
               the inverse of growth, on the same pressure gate, and floored at the mass its \
               membrane is built for. Growth was one-way: dissolving leaks mass to the water \
               and organelle teardown returns only what an organelle was built from, so \
               division was the only way a cell ever got smaller and division is refused to a \
               cell that is wedged. Off by default — unfloored it melts a slide, and floored it \
               does little for the predator it was built for. See docs/ZOO.md §10.8",
    },
    Field {
        path: "metabolism.rates.mass_upkeep",
        label: "mass upkeep",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "energy a tick to hold one whole unit of body mass. Upkeep otherwise depends only \
               on the loadout, so mass is free to carry and size costs nothing. Off by default: \
               a uniform cost lands hardest on the costliest loadout, which is always the \
               heterotroph — measured, this took predation from 73 meals to zero",
    },
    Field {
        path: "metabolism.rates.light_per_perimeter",
        label: "light per perimeter",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "bounds photosynthesis by the cell's own boundary rather than by its \
               chloroplast's param alone. Off by default and it binds at the wrong end: the \
               perimeter goes as the square root of mass, so it charges small cells and leaves \
               large ones untouched, and income was already capped by the mitochondrion anyway",
    },
    Field {
        path: "metabolism.rates.reserve_per_mass",
        label: "reserve per mass",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "extra energy a cell may bank per whole unit of its own mass before it starts \
               leaking. The one store that binds for a predator and nobody else — measured, a \
               predator sits at 101% of a flat reserve while its prey sit at 5%. Off by \
               default: it lets a cell afford to grow itself into a wedge it cannot leave",
    },
    Field {
        path: "metabolism.rates.growth_pressure",
        label: "growth pressure",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "how wedged a cell may be and still enlarge, against the same pressure division \
               reads. A cell with nowhere to put a daughter has nowhere to put more of itself \
               either, and until this existed only the first was true — a slide with a bounded \
               population still filled to 125% of its own area, and above 100% the packing is \
               not something a solver can fix. The matter stays in the cytoplasm, which is \
               bounded in its own right. Zero switches it off",
    },
    Field {
        path: "metabolism.rates.growth_rate",
        label: "growth rate",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "structural matter moved from cytoplasm into body per tick. Without it a lineage \
               halves in mass every division and stops after five or six",
    },
    Field {
        path: "metabolism.rates.repair_per_tick",
        label: "repair per tick",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "damage a cell can mend per tick. A fixed capacity, not a fraction — which is \
               what gives senescence a cause",
    },
    Field {
        path: "metabolism.rates.repair_energy_per_unit",
        label: "repair energy per unit",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "energy each unit of repair costs. A cell that cannot pay cannot mend",
    },
    Field {
        path: "metabolism.rates.lifespan",
        label: "lifespan",
        group: Group::Metabolism,
        unit: Unit::Count,
        note: "the age, in ticks, at which a cell dies however well it is doing; zero for none. \
               Unlike senescence it does not ask what the cell can afford, so it ends the rich \
               and the rigid as surely as the poor. A lineage lives on through daughters, who \
               start young",
    },
    Field {
        path: "metabolism.rates.senescence",
        label: "senescence",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "how fast wear grows with age. Mending costs energy and is capped, so a cell that \
               earns well lives long and one that does not falls behind sooner — but every cell \
               falls behind in the end. At zero a cell that can pay its repair bill lives for \
               ever, and a full slide is a photograph: no deaths, no carrion, no vacancies",
    },
    Field {
        path: "metabolism.rates.background_damage",
        label: "background damage",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "wear per tick that nothing inflicts. The nudge into oblivion for a cell that \
               does not respire and would otherwise have no clock at all",
    },
    Field {
        path: "metabolism.rates.metabolic_floor",
        label: "metabolic floor",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "upkeep every cell pays for being alive, before its organelles",
    },
    Field {
        path: "metabolism.rates.osmotic_threshold",
        label: "osmotic threshold",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "free solute a cell carries for nothing. Above it, holding matter costs energy \
               every tick — which is what makes a vacuole worth building, because what a \
               vacuole holds is out of solution and does not count",
    },
    Field {
        path: "metabolism.rates.osmotic_upkeep",
        label: "osmotic upkeep",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "turgor, per tick, at one whole interior capacity over the threshold, rising \
               with the square of the excess. Zero switches it off",
    },
    Field {
        path: "metabolism.rates.light_occlusion",
        label: "light occlusion",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "how much light a cell loses to the neighbours lying over it, per unit of the \
               pressure they exert. This is the only thing that makes light rival, and light is \
               the only resource a cell cannot manufacture — so it is what decides whether the \
               middle of a crowd is a bad place to be. Zero switches it off",
    },
    Field {
        path: "separation_relax",
        label: "separation relax",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "how much of a crowded cell's separation is shared out among the contacts asking \
               for it. Zero sums them, which converges fast and makes a pack buzz; one averages \
               them, which is still and converges so slowly a crowd never separates. An eighth \
               is where the curve turns",
    },
    Field {
        path: "metabolism.rates.rigidity_gain",
        label: "rigidity gain",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "how much stiffer a thick-walled, fully turgid cell is than a limp one. Turgor is \
               charged for everywhere else and buys nothing; this is what it buys. A rigid cell \
               keeps a larger incompressible core, so it is squashed less and reads its \
               neighbours as a count rather than as a depth. Zero switches it off",
    },
    Field {
        path: "metabolism.rates.energy_reserve",
        label: "energy reserve",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "energy a cell may bank for nothing. Above it the surplus leaks away as heat, \
               which is why a full cell is not a free battery",
    },
    Field {
        path: "metabolism.rates.energy_leak",
        label: "energy leak",
        group: Group::Metabolism,
        unit: Unit::Q10,
        note: "fraction of the surplus over the reserve that leaks each tick. Never more than \
               the surplus itself, so it drains a cell towards the reserve and cannot starve \
               one. Zero switches it off",
    },
    // --- chemistry ---
    Field {
        path: "metabolism.catalogue.metabolism.structural",
        label: "structural",
        group: Group::Chemistry,
        unit: Unit::Chemical,
        note: "what a body is built out of. Shared across pathways: a cell is one body \
               whatever it eats",
    },
    // --- junctions ---
    Field {
        path: "junctions.join_base_cost",
        label: "join base cost",
        group: Group::Junctions,
        unit: Unit::Q10,
        note: "energy to join with a matching key. Meant to be nearly free",
    },
    Field {
        path: "junctions.join_forced_penalty",
        label: "forced join penalty",
        group: Group::Junctions,
        unit: Unit::Q10,
        note: "extra energy per unit of the target's membrane when the key does not match. \
               What makes consent economic rather than absolute",
    },
    Field {
        path: "junctions.soft_max_range",
        label: "soft max range",
        group: Group::Junctions,
        unit: Unit::Pos,
        note: "a soft junction breaks beyond this",
    },
    Field {
        path: "junctions.breaking_strain",
        label: "breaking strain",
        group: Group::Junctions,
        unit: Unit::Pos,
        note: "a hard junction breaks this far past its rest length",
    },
    Field {
        path: "junctions.stiffness",
        label: "stiffness",
        group: Group::Junctions,
        unit: Unit::Fraction,
        note: "position error one solver iteration corrects",
    },
    Field {
        path: "junctions.iterations",
        label: "solver iterations",
        group: Group::Junctions,
        unit: Unit::Count,
        note: "Gauss-Seidel passes per tick. SPEC §8.4 says two or three",
    },
    Field {
        path: "junctions.muscle_range",
        label: "muscle range",
        group: Group::Junctions,
        unit: Unit::Pos,
        note: "how far JLEN may move a rest length from its natural value",
    },
    Field {
        path: "junctions.transfer_cost",
        label: "transfer cost",
        group: Group::Junctions,
        unit: Unit::Q10,
        note: "energy per unit moved across a soft junction",
    },
    Field {
        path: "junctions.probe_leaks_distance",
        label: "probe leaks distance",
        group: Group::Junctions,
        unit: Unit::Flag,
        note: "whether a failed JOIN reveals how close the key was. SPEC §8.2 is explicit that \
               this makes the key hill-climbable in about seven probes and parasitism trivial. \
               A knob for watching that happen deliberately, and off by default",
    },
    // --- ecology ---
    Field {
        path: "ecology.spike_damage",
        label: "spike damage",
        group: Group::Ecology,
        unit: Unit::Q10,
        note: "membrane damage a spike deals per tick per unit of extension",
    },
    Field {
        path: "ecology.spike_upkeep",
        label: "spike upkeep",
        group: Group::Ecology,
        unit: Unit::Q10,
        note: "energy a spike costs per tick per unit of extension. Violence is not free",
    },
    Field {
        path: "ecology.carrion_fraction",
        label: "carrion fraction",
        group: Group::Ecology,
        unit: Unit::Fraction,
        note: "a dead cell's structural mass that becomes carrion rather than returning \
               straight to the fluid",
    },
    Field {
        path: "ecology.digestion_rate",
        label: "digestion rate",
        group: Group::Ecology,
        unit: Unit::Q10,
        note: "carrion a lysosome digests per tick per unit of size",
    },
    Field {
        path: "ecology.digestion_efficiency",
        label: "digestion efficiency",
        group: Group::Ecology,
        unit: Unit::Fraction,
        note: "digested carrion that becomes usable substrate. The rest is waste, or a corpse \
               would be worth more than the cell that made it",
    },
    Field {
        path: "ecology.digestion_structural_share",
        label: "digestion, brick share",
        group: Group::Ecology,
        unit: Unit::Fraction,
        note: "of what digestion recovers, the share landing as structural matter rather than as \
               fuel. At zero a predator can pay its bills forever and never grow: a swallowed \
               body arrived as something to burn and nothing to build with, so it was fuel-rich \
               and brick-poor while the holdfast's filter — which has had the mirror of this \
               dial all along — was the reverse",
    },
    Field {
        path: "ecology.capture_efficiency",
        label: "capture efficiency",
        group: Group::Ecology,
        unit: Unit::Fraction,
        note: "captured detritus that becomes structural matter. The rest is waste, for the \
               reason digestion's is: a grain must never be worth more to the cell that caught \
               it than it was to the world",
    },
    Field {
        path: "ecology.capture_rate",
        label: "capture rate",
        group: Group::Ecology,
        unit: Unit::Fraction,
        note: "how much of a square's detritus one unit of filter takes per unit of flow going \
               past it. The one number that decides whether staying still is a living",
    },
    Field {
        path: "ecology.engulf_ratio",
        label: "mouthful",
        group: Group::Ecology,
        unit: Unit::Q10,
        note: "how many times a victim's own bulk a cell must be before it can swallow it whole. \
               The one number that decides whether being large is a strategy: everywhere else in \
               this engine size is a bill, and this is where it becomes a weapon. A victim's \
               shell counts towards its bulk, so lowering this makes armour matter more, not less",
    },
    Field {
        path: "ecology.engulf_crowd_relief",
        label: "pinned prey",
        group: Group::Ecology,
        unit: Unit::Q10,
        note: "how much easier a victim is to swallow for each neighbour pressing on it. A cell \
               wedged in a crowd cannot get away, so a mouth only somewhat bigger than it can \
               close over it. At zero a packed slide — everyone the same size — can never be eaten",
    },
    Field {
        path: "ecology.engulf_ratio_floor",
        label: "smallest mouthful",
        group: Group::Ecology,
        unit: Unit::Q10,
        note: "the least the mouthful can fall to however pinned the victim is. Never one or below: \
               nothing swallows something its own size",
    },
    Field {
        path: "ecology.kill_feeds_killer",
        label: "a kill is a meal",
        group: Group::Ecology,
        unit: Unit::Flag,
        note: "whether the cell whose spike lands the killing blow gets what its victim had. Off, \
               a spike kill feeds the water and anything near it, plants included, and a weapon is \
               worth only the room it clears",
    },
    Field {
        path: "ecology.engulf_energy",
        label: "swallowing cost",
        group: Group::Ecology,
        unit: Unit::Q10,
        note: "energy to swallow one unit of another cell's mass. Cheap enough and eating each \
               other is free; dear enough and nobody bothers, and the slide goes back to being a \
               mat of producers",
    },
    Field {
        path: "ecology.engulf_efficiency",
        label: "swallowing yield",
        group: Group::Ecology,
        unit: Unit::Fraction,
        note: "how much of a swallowed cell lands as usable structural matter. High on purpose: \
               a spike-and-scavenge kill returns perhaps a sixth of a corpse, and returns it as \
               something to burn rather than something to build with. This is the number that \
               makes eating other cells a living rather than a gesture",
    },
    Field {
        path: "ecology.engulf_charge_recovery",
        label: "charge recovered",
        group: Group::Ecology,
        unit: Unit::Fraction,
        note: "a swallowed cell's stored energy kept by the eater rather than dissipated. A prey \
               carries roughly ten times more charge than its flesh is worth once burnt, so at \
               zero a predator destroyed an order of magnitude more energy than it gained. \
               JXFER has moved charge between cells since M7, so a parasite could already drink \
               what a predator had to waste",
    },
    Field {
        path: "ecology.bleed_rate",
        label: "bleeding",
        group: Group::Ecology,
        unit: Unit::Q10,
        note: "how fast a wounded cell leaks its interior into the water, per unit of damage it \
               carries. Damage used to be entirely private — a hurt cell looked exactly like a \
               healthy one to every sensor there is — and this is what puts blood in the water \
               for a chemosensor to find. It is also the only mechanism here that rewards a \
               second attacker for the first one's work",
    },
    Field {
        path: "ecology.permeability_rate",
        label: "leakiness",
        group: Group::Ecology,
        unit: Unit::Q10,
        note: "how fast chemistry crosses a fully-open membrane, as a fraction of the difference \
               between inside and out. Zero is the perfect barrier every archetype was written \
               against; turn it up and dilute water starts to starve, a toxin in the square \
               becomes a weapon, and a vacuole becomes the only way to hold something without \
               losing it. The membrane's own control word decides how open any given cell is",
    },
    Field {
        path: "ecology.bleed_threshold",
        label: "wound depth",
        group: Group::Ecology,
        unit: Unit::Fraction,
        note: "how deep a wound has to be before it leaks, as a fraction of what the membrane \
               tolerates. A wound rather than wear: respiring at all makes peroxide, peroxide \
               damages the membrane, and repair holds that at an asymptote rather than at zero — \
               so without a threshold every cell on the slide bleeds all the time",
    },
    Field {
        path: "ecology.dissolve_rate",
        label: "dissolving",
        group: Group::Ecology,
        unit: Unit::Q10,
        note: "mass an exoenzyme dissolves off a neighbour per tick. What it takes goes into the \
               *water*, not into the digester, so this is the number that decides whether \
               dissolving your neighbour is a living or a gift to whoever is standing nearby",
    },
    Field {
        path: "minerals.interval",
        label: "weathering every",
        group: Group::Chemistry,
        unit: Unit::Count,
        note: "ticks between weathering steps. Rock is the slowest thing in the world and this is \
               where that is said — a sixteenth applied every tick and a whole one applied every \
               sixteenth are not the same mechanism when cells are driving the water in between, \
               and only the second reads as geology",
    },
    Field {
        path: "minerals.dissolve",
        label: "dissolving",
        group: Group::Chemistry,
        unit: Unit::Q10,
        note: "how much of a neighbouring square's *deficit* a solid gives up each step. Of the \
               deficit rather than of the stock, which is what makes it a solubility law: a wall \
               in saturated water dissolves not at all, and the same wall beside cells stripping \
               the water dissolves fast. That is biological weathering, and it costs no mechanism \
               of its own",
    },
    Field {
        path: "minerals.deposit",
        label: "depositing",
        group: Group::Chemistry,
        unit: Unit::Q10,
        note: "how much of a square's *excess* comes out of solution each step, onto rock it \
               already touches. Faster than dissolving by default, because supersaturated water \
               is the unstable state and should not sit: rock is quick to form and slow to give \
               up, which is why a spring builds a terrace in a season and takes an age to wear \
               one away",
    },
    Field {
        path: "minerals.nucleation",
        label: "nucleating at",
        group: Group::Chemistry,
        unit: Unit::Q10,
        note: "how far above saturation water has to run before a grain appears in it out of \
               nothing, as a multiple of the chemical's own solubility. Starting a crystal is \
               harder than growing one — a dissolved salt deposits happily onto rock it touches \
               at a concentration that would never begin a grain — and the gap between the two \
               lines is what keeps this the rare event rather than a second deposition rule. \
               Without it, water with no rock near it climbs without limit",
    },
    Field {
        path: "minerals.nucleation_slice",
        label: "nucleation scan",
        group: Group::Chemistry,
        unit: Unit::Count,
        note: "squares of one plane walked per weathering step looking for water above that line. \
               The whole slide is covered every `squares / this` steps, which on the weathering \
               cadence is thousands of ticks — the right timescale for rock appearing where there \
               was none, and the reason the search costs nothing per tick. Lower it and \
               nucleation gets slower, not rarer",
    },
    Field {
        path: "minerals.wall_threshold",
        label: "wall at",
        group: Group::Chemistry,
        unit: Unit::Q10,
        note: "solid on one square above which it *is* a wall — blocked, opaque to the fluid, \
               impassable. The wall is derived rather than declared: nothing sets a flag, \
               dissolution takes a square below this line and it opens, deposition takes it above \
               and it closes. Below it the same stock is a crust lying in open water",
    },
    Field {
        path: "minerals.buffer_rate",
        label: "buffer exchange",
        group: Group::Chemistry,
        unit: Unit::Q10,
        note: "how fast the carbonate pool and the dissolved CO2 swap places each weathering \
               step, towards the parity the pH reading calls neutral. **This is the buffer's \
               time constant and both ends of it are failure modes**: fast, and the slide sits \
               at pH 7 and nothing a crowd does to its own water is ever visible; slow or off, \
               and pH is a ratio of something biology drives hard against something that never \
               moves — measured, it pins at the top of the scale by tick 6,000 and stays there. \
               It also makes carbonate a slow carbon reservoir, which is what a reef locks away",
    },
    Field {
        path: "minerals.calcite_saturation",
        label: "calcite at",
        group: Group::Chemistry,
        unit: Unit::Q10,
        note: "the concentration at which calcium and carbonate are at equilibrium, as a \
               geometric mean of the two rather than as a product — so it reads directly, \
               \"above this much of each, a square lays down reef\". The pair is not governed by \
               the per-mineral solubility above: they come out of solution together, on this and \
               on a pH, which is what makes a calcite reef weather differently from a silica one",
    },
    Field {
        path: "minerals.calcite_ph",
        label: "calcite pH",
        group: Group::Chemistry,
        unit: Unit::Q10,
        note: "the pH at or above which calcite forms and below which it dissolves. **The \
               coupling the carbonate system exists for**: above the line a photosynthesising mat \
               lays down reef, below it a respiring crowd takes it back up, and the carbonate \
               returning to the water raises the buffer and resists further acidification. Set it \
               below neutral and a slide precipitates from its first tick, which is an answer \
               before there is a question",
    },
    Field {
        path: "minerals.calcite_rate",
        label: "calcite rate",
        group: Group::Chemistry,
        unit: Unit::Q10,
        note: "how much of the distance to equilibrium calcite moves each weathering step, in \
               either direction. Rock is the slowest thing in the world and this is where that is \
               said for the reef",
    },
    Field {
        path: "ecology.em_range",
        label: "sight range",
        group: Group::Ecology,
        unit: Unit::Count,
        note: "how far a photosensor sees other cells glowing. The scan is a square of side \
               2r+1 and the cell doing the looking pays for it, so this is the number that \
               decides whether seeing is cheap",
    },
    Field {
        path: "ecology.crowding_damage",
        label: "crowding damage",
        group: Group::Ecology,
        unit: Unit::Q10,
        note: "membrane damage a tick per whole radius a cell is pressed into by cells it is \
               not joined to. Zero by default, on the evidence: measured against a run with it \
               on, it moved the settled population by 1.3% and killed almost nobody, because \
               the damage goes through the membrane and a cell with energy just repairs it. \
               What bounds a crowd is split pressure, which refuses the division instead. Kept \
               for scenarios about being crushed. Cells joined by junctions are exempt — tissue \
               is meant to be packed",
    },
    Field {
        path: "ecology.crowding_reference_radius",
        label: "crowding reference radius",
        group: Group::Ecology,
        unit: Unit::Q10,
        note: "the cell size at which crowding damage is charged at face value. Smaller cells \
               pay proportionally more, which is what stops a crowded population escaping the \
               charge by shrinking — the damage is otherwise a pure ratio and reads the same \
               for a slide of big cells as for a slide of shards. Surface over contents: a \
               membrane goes as the square of the radius and what it holds as the cube",
    },
    Field {
        path: "ecology.crowding_grace",
        label: "crowding grace",
        group: Group::Ecology,
        unit: Unit::Count,
        note: "ticks after birth before a cell is charged for being crowded. Dividing is being \
               crowded — a daughter has nowhere to go but on top of its mother — so without \
               this the price of reproducing is a wound to both of them",
    },
];

/// The prefix the metabolic pathways live under (M10.3).
///
/// A grid rather than rows, for the same reason as the catalogue: four reactions of four
/// chemicals each reads as a table of what turns into what, and as sixteen unrelated dropdowns
/// in a form.
pub const PATHWAY_PREFIX: &str = "metabolism.catalogue.metabolism.pathways.";

/// The four chemicals each pathway names, as (suffix, column heading).
///
/// In reaction order rather than declaration order, because that is how it reads:
/// `substrate + oxidant -> waste`, with the reactive share coming off the waste.
pub const PATHWAY_COLUMNS: [(&str, &str); 4] = [
    ("substrate", "burns"),
    ("oxidant", "with"),
    ("waste", "into"),
    ("reactive", "and poison"),
];

/// The prefix the organelle catalogue's per-entry costs live under.
///
/// Drawn as a grid rather than as rows in a tab — sixteen entries of seven numbers each is a
/// hundred and twelve fields, which is a table, not a form.
pub const CATALOGUE_PREFIX: &str = "metabolism.catalogue.specs.";

/// The seven numbers each catalogue entry carries, as (suffix, column heading).
pub const CATALOGUE_COLUMNS: [(&str, &str); 27] = [
    ("build_matter", "matter"),
    ("build_matter_per_param", "matter/size"),
    ("build_energy", "energy"),
    ("build_ticks", "ticks"),
    ("upkeep", "upkeep"),
    ("upkeep_per_param", "upkeep/size"),
    // How much of the upkeep a genome can switch off by closing `control[0]`. Non-zero on the
    // five types where that word gates the organelle's output; zeroing the column poses a world
    // where dormancy is impossible, which is a regime worth being able to set from this page.
    ("upkeep_throttled", "dormancy"),
    ("teardown_recovery", "recovered"),
    // The recipe: what a type costs *beyond* structural matter, one column per chemical.
    //
    // Nineteen columns of which most are zero on every shipped entry, which is an honest
    // picture of a sparse table rather than a good one to look at. They are here because the
    // test below holds the page to covering the whole catalogue — a number the engine reads and
    // the rules page cannot show is a number that silently stops matching what is running.
    //
    // The labels are the default chemical table's names. A scenario that renames a chemical will
    // disagree with the header, which is the same liberty the overlay legend takes.
    ("build_trace.0", "signal a"),
    ("build_trace.1", "signal b"),
    ("build_trace.2", "signal c"),
    ("build_trace.3", "signal d"),
    ("build_trace.4", "carbon"),
    ("build_trace.5", "nitrogen"),
    ("build_trace.6", "phosphorus"),
    ("build_trace.7", "silicon"),
    ("build_trace.8", "sugar"),
    ("build_trace.9", "lipid"),
    ("build_trace.10", "sulphide"),
    ("build_trace.11", "CO2"),
    ("build_trace.12", "detritus"),
    ("build_trace.13", "peroxide"),
    ("build_trace.14", "oxygen"),
    ("build_trace.15", "carrion"),
    ("build_trace.16", "dinitrogen"),
    ("build_trace.17", "calcium"),
    ("build_trace.18", "carbonate"),
];

/// The fields in one group, in table order.
#[must_use]
pub fn group(group: Group) -> Vec<&'static Field> {
    FIELDS.iter().filter(|f| f.group == group).collect()
}

/// Look a parameter's description up by path.
#[must_use]
pub fn describe(path: &str) -> Option<&'static Field> {
    FIELDS.iter().find(|f| f.path == path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mm_core::biology::BiologyConfig;

    #[test]
    fn every_parameter_has_a_description() {
        // The drift guard, and the reason the generic traversal is worth having. A parameter
        // added to `BiologyConfig` appears in `mm_core::params::fields` for free — and this
        // fails until somebody has said what it is, rather than it appearing in the editor as
        // a nameless number or, worse, not appearing at all.
        let config = BiologyConfig::default();
        let missing: Vec<String> = mm_core::params::fields(&config)
            .into_iter()
            .map(|(path, _)| path)
            .filter(|path| !path.starts_with(CATALOGUE_PREFIX))
            .filter(|path| !path.starts_with(PATHWAY_PREFIX))
            .filter(|path| describe(path).is_none())
            .collect();
        assert!(
            missing.is_empty(),
            "parameters with no description in params.rs: {missing:#?}"
        );
    }

    #[test]
    fn every_description_names_a_real_parameter() {
        // The other direction: a field renamed in `mm-core` must not leave a row here that
        // edits nothing. Without this the editor would silently stop applying it.
        let config = BiologyConfig::default();
        let real: Vec<String> = mm_core::params::fields(&config)
            .into_iter()
            .map(|(path, _)| path)
            .collect();
        for field in FIELDS {
            assert!(
                real.iter().any(|p| p == field.path),
                "`{}` is described here but does not exist",
                field.path
            );
        }
    }

    #[test]
    fn every_catalogue_column_exists() {
        let config = BiologyConfig::default();
        let real: Vec<String> = mm_core::params::fields(&config)
            .into_iter()
            .map(|(path, _)| path)
            .collect();
        for (suffix, _) in CATALOGUE_COLUMNS {
            let path = format!("{CATALOGUE_PREFIX}0.{suffix}");
            assert!(real.contains(&path), "`{path}` does not exist");
        }
        // And between the two the whole catalogue is covered, so nothing in it is uneditable.
        let catalogue: Vec<&String> = real
            .iter()
            .filter(|p| p.starts_with(CATALOGUE_PREFIX))
            .collect();
        assert_eq!(
            catalogue.len(),
            mm_core::organelle::CATALOGUE_SIZE * CATALOGUE_COLUMNS.len(),
            "the catalogue has fields no column covers"
        );
    }

    #[test]
    fn every_pathway_column_exists_and_the_grid_covers_the_lot() {
        let config = BiologyConfig::default();
        let real: Vec<String> = mm_core::params::fields(&config)
            .into_iter()
            .map(|(path, _)| path)
            .collect();
        for (suffix, _) in PATHWAY_COLUMNS {
            let path = format!("{PATHWAY_PREFIX}0.{suffix}");
            assert!(real.contains(&path), "`{path}` does not exist");
        }
        let covered: Vec<&String> = real
            .iter()
            .filter(|p| p.starts_with(PATHWAY_PREFIX))
            .collect();
        assert_eq!(
            covered.len(),
            mm_core::organelle::PATHWAY_COUNT * PATHWAY_COLUMNS.len(),
            "a pathway has fields no column covers"
        );
    }

    #[test]
    fn every_field_is_in_exactly_one_group_and_no_group_is_empty() {
        for g in Group::ALL {
            assert!(!group(g).is_empty(), "{} has no parameters", g.title());
        }
        let grouped: usize = Group::ALL.iter().map(|g| group(*g).len()).sum();
        assert_eq!(grouped, FIELDS.len(), "a field is in no group, or in two");
    }

    #[test]
    fn no_two_fields_share_a_path() {
        let mut paths: Vec<&str> = FIELDS.iter().map(|f| f.path).collect();
        let count = paths.len();
        paths.sort_unstable();
        paths.dedup();
        assert_eq!(paths.len(), count, "two rows edit the same parameter");
    }

    #[test]
    fn readings_are_offered_where_a_raw_number_is_unreadable_and_not_otherwise() {
        let names: Vec<String> = (0..16).map(|i| format!("chem{i}")).collect();

        let q10 = describe("division_energy").unwrap();
        assert_eq!(
            q10.reading(Value::Int(20_480), &names).as_deref(),
            Some("20.00")
        );

        let fraction = describe("metabolism.rates.reactive_fraction").unwrap();
        assert_eq!(
            fraction.reading(Value::Int(512), &names).as_deref(),
            Some("50.0%")
        );

        let chemical = describe("structural_chemical").unwrap();
        assert_eq!(
            chemical.reading(Value::Int(4), &names).as_deref(),
            Some("chem4")
        );

        let chance = describe("mutation.point").unwrap();
        assert_eq!(
            chance.reading(Value::Int(64), &names).as_deref(),
            Some("1 in 1024")
        );
        // Zero is off, not one-in-infinity or a division by zero.
        assert_eq!(
            chance.reading(Value::Int(0), &names).as_deref(),
            Some("never")
        );

        // A count is already its own reading, and repeating it would be noise.
        let count = describe("junctions.iterations").unwrap();
        assert_eq!(count.reading(Value::Int(3), &names), None);
    }

    #[test]
    fn a_chemical_index_out_of_range_reads_as_nothing_rather_than_panicking() {
        let names: Vec<String> = vec!["only".to_string()];
        let chemical = describe("structural_chemical").unwrap();
        assert_eq!(chemical.reading(Value::Int(9), &names), None);
        assert_eq!(chemical.reading(Value::Int(-1), &names), None);
    }
}
