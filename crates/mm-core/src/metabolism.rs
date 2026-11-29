//! The matter loop and the energy ledger it runs through (SPEC §7.2, §7.3).
//!
//! # Why the loop has to close
//!
//! Matter is exactly conserved, which means a world with only consumers in it runs down into
//! an all-waste equilibrium and dies — not as a balancing failure but as an arithmetic
//! certainty. Closing it needs a primary producer:
//!
//! ```text
//! mitochondrion:  substrate + oxidant  ->  waste + waste   + energy
//! chloroplast:    waste + waste + light ->  substrate + oxidant
//! ```
//!
//! Two units of matter in, two units out, in both directions. Light is the only thing
//! entering from outside, and it is the only reason the biosphere does not equilibrate. That
//! is the entropy story the whole simulation exists to display: a cell is a dissipative
//! structure, maintaining local order by consuming a gradient and exporting disorder.
//!
//! # Energy is accounted, not conserved
//!
//! I5 says `energy_in == energy_out + Δenergy_stored`, exactly, in integer units. Energy is
//! *not* conserved — it degrades — so the claim is bookkeeping rather than physics, and it
//! only means anything if "stored" is defined precisely enough to recompute independently.
//!
//! Stored energy lives in two places:
//!
//! * the energy each living cell holds, and
//! * the **latent energy** of the substrate chemical, wherever it is — inside a cell or
//!   dissolved in the fluid. A unit of sugar is energy that has not been spent yet, and
//!   pretending otherwise would make photosynthesis look like it created energy from nothing
//!   and respiration look like it destroyed it.
//!
//! So every transaction here moves energy between those two pots and the ledger, and
//! [`recompute_stored`] adds them up from the world so the claim can be checked against
//! something that is not itself.
//!
//! Both conversions are lossy, and deliberately: photosynthesis banks less than the light it
//! catches, respiration recovers less than the substrate holds, and the difference is
//! dissipated as heat. Without that there would be no dissipation rate to plot and no reason
//! for a cell to be anything other than a battery.

use crate::cell::CellArena;
use crate::chem::{ChemTable, CHEM_COUNT};
use crate::fixed::{q10, q10_scale, Q10_ONE};
use crate::ledger::Ledger;
use rayon::prelude::*;

/// One cell's photosynthetic and respiratory capacity, per pathway, worked out before the
/// sequential loop starts. See [`MetabolismConfig::capacities_into`].
///
/// Scratch: derived fresh from the organelle loadout every tick, so two worlds that differ only
/// in what is left here are the same world, and it is excluded from equality, hashing and
/// snapshots — exactly as `World::radii` and `World::crowding` are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Capacities {
    pub photosynthesis: [i32; crate::organelle::PATHWAY_COUNT],
    /// The chloroplast's pair: fixation driven by a mineral instead of by the light field.
    pub chemosynthesis: [i32; crate::organelle::PATHWAY_COUNT],
    pub respiration: [i32; crate::organelle::PATHWAY_COUNT],
    /// What this cell's organelles cost to maintain, before the floor and the cytoplasm terms.
    ///
    /// Here rather than in the sequential loop because it is a third walk of the same sixteen
    /// slots the two arrays above already walk, and `capacities_into` runs on every core while
    /// the loop that consumed it runs on one.
    ///
    /// Exact, and the reason is worth stating because the neighbouring hoist is *not* legal:
    /// upkeep depends only on the loadout — its types, its `param`s and, since
    /// `OrganelleSpec::upkeep_throttled`, its control words — and nothing in the sequential loop
    /// builds, tears down, retypes or re-throttles an organelle. The construction pass that does
    /// runs earlier, and `OSET` is a VM instruction and so belongs to the execute phase, which is
    /// a different phase again. A throttle closed this tick is therefore charged from the next
    /// one, exactly as it is *rated* from the next one by `capacity_by_pathway` above — the cost
    /// and the output move together, which keeps a genome from ever seeing one without the other. `osmotic_load` cannot move here for exactly the opposite reason: it
    /// reads the cytoplasm, which photosynthesis, respiration and growth all rewrite before the
    /// upkeep block asks for it, so hoisting it would price a cell's turgor on chemistry it no
    /// longer holds.
    pub upkeep: i32,
    /// What this cell may bank before it starts leaking — see [`MetabolicRates::reserve_per_mass`].
    ///
    /// Here for the same reason `upkeep` is: it depends on mass, and nothing between this pass and
    /// the upkeep block changes a cell's mass. Growth and division both run later in the tick.
    pub reserve: i32,
    /// How much of its own reactive byproduct this cell's lysosomes can decompose a tick, by
    /// pathway.
    ///
    /// Catalase. The fourth of these hoists and exact for the same reason the others are: it is a
    /// function of the organelle slots alone, and nothing in the sequential loop builds, tears
    /// down or retypes one.
    pub catalase: [i32; crate::organelle::PATHWAY_COUNT],
    /// How much solute this cell's vacuoles hold out of the osmotic reckoning.
    ///
    /// The loadout-dependent half of `biology::osmotic_load`, and the last instance of the same
    /// hoist: it was a walk of all sixteen slots per cell per tick looking for vacuoles, which
    /// two of the twenty shipped genomes build. The other half of that function sums the live
    /// cytoplasm and stays in the sequential loop, because the loop rewrites it.
    pub sequestered: i64,
}

use crate::organelle::{MetabolicChemistry, OrganelleCatalogue, OrganelleType, PATHWAY_COUNT};

/// Cells per parallel task in [`MetabolismConfig::step`].
///
/// Large enough that a worker amortises its ledger, its report and its starving list over a run
/// of cells rather than paying for them per cell, and small enough that fifty thousand cells is
/// still a few hundred tasks and rayon can balance them.
const CELLS_PER_TASK: usize = 1024;

/// What one worker accumulated over its chunk of the arena.
#[derive(Default)]
struct Part {
    /// Converts and absorptions, as a delta from `Ledger::default()`.
    ledger: Ledger,
    /// What this chunk's cells asked to dissipate. Settled globally; see `step`.
    dissipate: i64,
    /// Cells that could not pay, in slot order within the chunk.
    starving: Vec<crate::cell::CellId>,
    report: MetabolicReport,
}

/// The parts of a cell's metabolism that its own worker cannot finish.
#[derive(Clone, Copy, Default)]
struct CellFate {
    dissipate: i64,
    poisoned: bool,
    starved: bool,
}

/// Add to one band of a cell's emission signature. `CellArena::emit_energy`, from the slice.
fn emit_into(emission: &mut [i32; OrganelleType::EM_BANDS], band: usize, amount: i32) {
    if amount <= 0 {
        return;
    }
    let b = band % OrganelleType::EM_BANDS;
    emission[b] = emission[b].saturating_add(amount);
}
use crate::substrate::Substrate;

/// How much of what it catches each conversion keeps, `Q10`.
///
/// Scenario data at M8; named constants here so the numbers are visible rather than buried in
/// the arithmetic that uses them.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct MetabolicRates {
    /// Fraction of a square's bioavailable nitrogen that reverts to the inert pool per fluid
    /// step, in water with no oxidant at all, `Q10`.
    ///
    /// **Denitrification, and it is deliberately the small arrow.** In a mature ecosystem the
    /// internal recycling of nitrogen runs one to two orders of magnitude larger than either
    /// fixation or this: soil nitrogen turns over many times a season while fixation trickles in
    /// and denitrification leaks out. Those two set the size of the bioavailable pool over long
    /// timescales; ammonification — which here is `build_trace` coming back at a death — sets how
    /// fast anything can grow within it.
    ///
    /// Gated on the water being *anoxic*, which is what makes it the counterpart of
    /// [`MetabolicRates::fixation_inhibition`] rather than a second knob doing the same job.
    /// Fixation is stopped by oxidant inside a cell; reversion is switched on by the absence of
    /// oxidant outside one. So an anoxic pocket is simultaneously the best place to fix and the
    /// place the pool leaks from, which is a balance point rather than a ratchet.
    ///
    /// # Zero for now, on the same argument `bleed_rate` ships at zero
    ///
    /// The leak is the term to tune *last*, once the internal loop's speed is known, and that
    /// measurement has not been taken. The mechanism is here and `tests/nitrogen.rs` holds it to
    /// working; what it should be set to is a question for a sweep rather than a number chosen
    /// now.
    pub denitrification_rate: i32,
    /// Oxidant at which reversion has stopped completely, `Q10`. Below it the rate scales up as
    /// the water gets more anoxic; at or above it, nothing reverts.
    pub denitrification_oxidant: i32,
    /// Energy to fix one `Q10` of dinitrogen into bioavailable nitrogen.
    ///
    /// **Deliberately brutal.** Real fixation costs about sixteen ATP per molecule, which is why
    /// it is rare, confined to a specialist minority, and why everything else in the biosphere
    /// lives off nitrogen some diazotroph already fixed. The price here has to be high enough
    /// that a diazosome never pays as a cheap route to matter — it is a way to reach a pool
    /// nothing else can touch, and that is the only thing it should ever be worth.
    pub fixation_energy: i32,
    /// Interior oxidant at which a diazosome is completely shut down, `Q10`.
    ///
    /// Low enough that an ordinary respiring cell inhibits its own fixation, which is the trade:
    /// a lineage that wants to fix nitrogen has to give up burning things, or wall itself off, or
    /// hand the job to a neighbour and take the matter back through a junction. All three are
    /// real answers and the engine already has the parts for each.
    pub fixation_inhibition: i32,
    /// Fraction of absorbed light that ends up banked as substrate rather than heat.
    pub photosynthesis_efficiency: i32,
    /// Fraction of a substrate's latent energy a mitochondrion recovers.
    pub respiration_efficiency: i32,
    /// Fraction of respiration's exhaust that comes out reactive rather than inert, `Q10`.
    ///
    /// This is the cost of breathing. Matter still balances exactly — the same two units come
    /// out either way — but some of them come out as a poison, so a cell that respires is
    /// slowly damaging itself and has to excrete or repair to keep up. It is why a well-fed
    /// cell is not immortal, and therefore why a population at carrying capacity still turns
    /// over and selection still has something to act on.
    pub reactive_fraction: i32,
    /// Matter one unit of `param` can convert per tick, `Q10` — every converting organelle but the
    /// chloroplast, which has [`MetabolicRates::photosynthesis_per_param`].
    pub throughput_per_param: i32,
    /// Substrate one unit of chloroplast `param` can fix per tick in full light, `Q10`.
    ///
    /// Its own rate rather than [`MetabolicRates::throughput_per_param`], and that separation is
    /// the point. With one rate for both, the library's habit of a param-60 chloroplast beside a
    /// param-50 mitochondrion meant every lit cell fixed more than it could burn — so its income
    /// was capped by the *mitochondrion*, light never bound anything, shading had nothing to bite
    /// on, and a heterotroph's food could only ever be redundant to a cell that photosynthesised
    /// (`docs/ECONOMY.md` §1, `docs/ZOO.md` §2). Below the mitochondrion's rate a plant is limited
    /// by the light falling on it, and its mitochondrion has spare capacity that only food can
    /// fill.
    pub photosynthesis_per_param: i32,
    /// Latent energy per unit of substrate chemical, `Q10` energy per `Q10` matter.
    ///
    /// Read from the chemical table's `energy_yield` in a scenario; kept here as the fallback
    /// so the loop is well-defined even for a table that says nothing.
    pub latent_per_substrate: i32,
    /// How much of a toxin a cell tolerates before it starts taking damage, `Q10`.
    ///
    /// SPEC §7.1 defines `toxicity` as "membrane damage per unit **above threshold**"; this
    /// is that threshold. Below it a cell is coping, above it the toxin is doing harm — which
    /// is what makes a toxin something to avoid or excrete rather than a flat tax on being
    /// alive.
    pub toxicity_threshold: i32,
    /// Structural matter a cell moves from its cytoplasm into its body per tick, `Q10`.
    ///
    /// This is growth, and without it a cell is stuck at whatever mass it was born with.
    /// Division halves mass, so a lineage that could not put matter back would shrink by half
    /// every generation and stop dividing after five or six — which is exactly what happened
    /// before this existed, and it looked like a carrying capacity rather than like a bug.
    pub growth_rate: i32,
    /// How wedged a cell may be and still enlarge, `Q10`, against the same per-cell pressure
    /// `BiologyConfig::split_pressure` reads: one unit per neighbour bottomed out on its core.
    ///
    /// A cell with nowhere to put a daughter also has nowhere to put more of itself, and until
    /// this existed only the first of those was true. A slide with a bounded population still
    /// filled to 125% of its own area, because division stopped and growth did not — and above
    /// 100% the packing is not something any solver can fix.
    ///
    /// Zero switches it off, for a scenario that wants growth unconstrained.
    pub growth_pressure: i32,

    /// Structural matter a **wedged** cell moves back out of its body into its cytoplasm per
    /// tick, `Q10`. The inverse of [`MetabolicRates::growth_rate`], on the same pressure gate.
    ///
    /// # The trap this exists to open
    ///
    /// Growth was one-way. `growth_rate` moves cytoplasm into the body and nothing moved it
    /// back: `ecology::dissolve_rate` leaks structural mass to the *water*, which is a loss and
    /// not a recovery, and `teardown_recovery` returns what an organelle was built from and not
    /// what the body is made of. So **division was the only way a cell ever got smaller** — and
    /// division is refused to a cell that is wedged, by `BiologyConfig::split_pressure`.
    ///
    /// That makes size a one-way trap with no exit, and it is measured. `tests/why_they_sit_still.rs`
    /// followed twelve engulfers introduced into a settled slide: mass 183, energy 5,685 against
    /// a `division_energy` of 20, `poor` and `small` both zero, and **`wedged` in every sample
    /// for forty thousand ticks**. Not one birth. They were not short of anything — they were too
    /// big to divide, and too big to stop being too big.
    ///
    /// It lands hardest on predators, because size *is* the predatory strategy here:
    /// `engulf_ratio` asks for twice the victim's mass and `junction::reach` grows with radius,
    /// so an engulfer is built to get large and then has nowhere to go. It is also most of the
    /// lag in every predator introduction ever measured on this project — the wait for one cell
    /// to be un-wedged at the right moment, after which halving compounds and the population
    /// turns explosive.
    ///
    /// # Why shrinking under pressure rather than under starvation
    ///
    /// Starvation-triggered catabolism is the more familiar mechanism and it does not fix this:
    /// the trapped cells are *rich*. What they are is squeezed, and a squeezed cell giving up
    /// volume is ordinary physics — turgor is lost before a wall is. Gating it on
    /// `growth_pressure`, the same reading that stops a wedged cell enlarging, makes the pair
    /// symmetric: above the gate a cell may not grow, and shrinks instead until it is under it.
    ///
    /// Conserving, and by the same argument growth is: the same chemical, moved from the body
    /// back to the cytoplasm, both compartments counted by `World::total_matter`, so it needs no
    /// ledger entry. Bounded by `biology::interior_capacity`, so a cell with a full cytoplasm
    /// cannot shrink into nowhere.
    pub catabolism_rate: i32,
    /// Damage a cell repairs per tick, `Q10`. A rate, not a fraction.
    ///
    /// Fixed capacity rather than a proportion, and the difference decides whether anything
    /// ever ages. Repairing a *fraction* of accumulated damage means damage asymptotes at
    /// `inflicted / fraction`: a cell either sits below its tolerance forever or crosses it
    /// immediately, with nothing in between and no lifespan to speak of. A fixed capacity
    /// means damage grows at `inflicted - repair`, so a cell that is poisoning itself faster
    /// than it can mend has a definite and finite life — and one that respires harder has a
    /// shorter one. That is senescence with a cause.
    ///
    /// Repair costs energy: see `repair_energy_per_unit`.
    pub repair_per_tick: i32,

    /// Energy to mend one `Q10` unit of damage.
    ///
    /// Repair used to be free, which made the whole damage mechanism a one-way filter: a cell
    /// either out-repaired its poison or it did not, and the choice cost it nothing either
    /// way. Charging for it turns maintenance into part of the metabolic budget, so a cell
    /// that is only just breaking even ages, and a cell that is doing well does not.
    pub repair_energy_per_unit: i32,

    /// Damage every cell takes per tick, whatever it is doing, `Q10`.
    ///
    /// Wear. Nothing in the engine aged a cell that did not respire: peroxide is respiration's
    /// byproduct, so a cell with no mitochondrion made no poison, took no damage and lived
    /// forever. Measured, that was between 44% and 80% of a soup — inert hulls with about one
    /// organelle, ages in the tens of thousands and energy still climbing.
    ///
    /// This is deliberately *not* an age limit. Nothing counts a cell's birthdays and nothing
    /// kills it for reaching a number. Damage accrues at a flat rate and repair costs energy,
    /// so a cell lives exactly as long as it can afford to keep mending itself — which makes
    /// lifespan a consequence of how well it earns rather than a constant somebody chose. A
    /// thriving cell pays it out of pocket and never notices; one that has stopped earning
    /// falls behind and eventually fails its own membrane.
    pub background_damage: i32,
    /// How fast wear grows with age: each `Q10_ONE` here adds another
    /// [`MetabolicRates::background_damage`] of wear per tick for every 1024 ticks a cell has
    /// lived. `Q10`.
    ///
    /// Still not an age limit in the sense the note above means — nothing counts birthdays and
    /// kills at a number. Wear rises, mending it costs energy and is capped at
    /// [`MetabolicRates::repair_per_tick`], so a cell that earns well lives long and one that
    /// does not falls behind sooner. What it changes is that *every* cell falls behind in the
    /// end. Without it a settled slide was a photograph — sixty-five deaths per million cell-ticks
    /// on the soup, and none at all under rival light (`docs/ZOO.md` §10.2) — because a cell that
    /// can pay its flat repair bill lives forever, and a slide of immortals stuck at carrying
    /// capacity produces no carrion, no vacancies and nothing for anything else to eat or to grow
    /// into. Age is ticks since *birth*, so a mother ages and her daughters start young: a
    /// lineage lives on through them.
    ///
    /// Zero reproduces the engine before it existed.
    pub senescence: i32,
    /// The age, in ticks, at which a cell dies however well it is doing. Zero for none.
    ///
    /// The form of ageing that does not ask what a cell can afford. `senescence` above makes wear
    /// grow with age and lets a cell pay to mend it, so its cost falls on the poor first — and in a
    /// dim world every cell is poor, which is why it emptied the dim worlds at every strength
    /// measured (`docs/ECONOMY.md` §20). And a cell that can always pay never dies of it: the
    /// thick-walled marbles of `the_marbles` and the well-fed sleepers of `the_short_night` sat
    /// for 60,000 ticks without a death (§22). A lifespan ends them all alike. Age is ticks since
    /// birth, so a mother ages and her daughters start at nothing — a lineage lives on through
    /// them, as long as it divides at least once a lifetime.
    pub lifespan: u32,

    /// The cost of being alive at all, `Q10` energy per tick, before any organelle is paid
    /// for.
    ///
    /// Charged per *cell*, not per organelle, and that is the whole point. Organelle upkeep
    /// scales with what a cell is carrying, so a cell that sheds its organelles sheds its
    /// costs: a bare membrane at `param 24` pays 80 `Q10` a tick and nothing else, which it
    /// can meet forever. Measured, between 55% and 80% of a soup was cells with roughly one
    /// organelle, no nucleus, ages in the thousands and energy still climbing — immortal
    /// because doing nothing had no floor under it.
    ///
    /// Attaching the cost to the membrane instead would have been evadable by shrinking its
    /// `param` towards zero, which is the same hole one step along.
    ///
    /// Deliberately small: a nudge towards oblivion rather than a cull. A working cell should
    /// not notice it; a hull that has stopped doing anything should take thousands of ticks to
    /// go. It is a first value and expected to move — it is also the single biggest dial on
    /// the carrying capacity of every scenario at once, so it wants measuring rather than
    /// guessing at.
    pub metabolic_floor: i32,

    /// Energy per tick to hold one whole unit of body mass, `Q10`.
    ///
    /// **Zero by default, and the default is the thing being questioned.** Upkeep in this engine
    /// is a function of the loadout and nothing else — types, `param`s and control words — so a
    /// cell of mass 400 and one of mass 20 carrying the same organelles pay the same bill. Mass
    /// is free to hold. `docs/ZOO.md` §9 caught the same hole from the build side ("`build_matter`
    /// is a flat mass gain with almost no upkeep attached ... a hole in the cost model rather
    /// than a strategy") and left it unexplored.
    ///
    /// In a real cell maintenance scales with biomass — most of an organism's energy budget goes
    /// on staying alive, and there is proportionally more to keep alive as it grows. Pairing this
    /// with [`MetabolicRates::light_per_perimeter`] is what makes size cost something on one side
    /// of the books while paying less on the other, which is the trade-off that stops everything
    /// in the library carrying a chloroplast.
    ///
    /// Charged in the same block as the floor and turgor, so a cell that cannot meet it starves
    /// smoothly rather than dying at a threshold.
    pub mass_upkeep: i32,

    /// Photosynthetic capacity per `Q10` of the cell's perimeter. Zero switches the bound off.
    ///
    /// Without it a chloroplast's output depends on its `param` and the light at the cell's
    /// square and on nothing else, so a param-60 chloroplast fixes the same amount in a mass-20
    /// cell as in a mass-206 one. That is why `docs/ECONOMY.md` §1's `gross` column is a flat
    /// 2,400 across all fourteen shipped genomes: the flatness is not a pricing accident, it is
    /// the absence of any size term in the income expression.
    ///
    /// # Why the perimeter and not the area
    ///
    /// In life the divergence is income with intercepted *surface* against maintenance with
    /// *volume*, so income per unit mass falls as `1/r` and photoautotrophy stops paying above
    /// some size — which is why nothing large, fast and motile lives on light. This substrate is
    /// two-dimensional and `biology::radius` is `Q10_ONE/4 + sqrt(mass)*Q10_ONE/8`, so mass is
    /// already proportional to *area*: bounding by area would be linear in mass and would impose
    /// no penalty at all. The perimeter goes as `r`, so it goes as `sqrt(mass)`, which reproduces
    /// the real exponent gap against a mass-proportional cost.
    ///
    /// It also has a mechanism rather than being a curve fit: light reaches the machinery through
    /// the membrane, and in cyanobacteria the photosynthetic membranes really are peripheral.
    ///
    /// # Measured, and it does not do what the paragraphs above expect
    ///
    /// `tests/size_tradeoff.rs` swept it against [`MetabolicRates::mass_upkeep`] and the share of
    /// every lineage carrying a chloroplast stayed at 976–1000 permille in all seven arms. Two
    /// reasons, and the second is the one that matters:
    ///
    /// * **it binds at the wrong end.** At 512 a mass-60 cell's perimeter admits about 3,917
    ///   `Q10` against a param-60 chloroplast's 3,840, so the bound never binds above mass ~58
    ///   and only *small* cells are charged. Making income go as `sqrt(mass)` penalises the
    ///   small, not the large — the penalty for size was always going to have to come from the
    ///   cost side.
    /// * **income was already flat.** Fixation is capped by the mitochondrion at 2,400 whatever
    ///   the chloroplast does, so bounding it again changes nothing at the sizes that matter.
    ///
    /// And pairing it with a mass charge does not rescue it, because **heterotroph income does
    /// not scale with size either**: a cell "swallows at most one thing a tick" however big it
    /// is, and digestion is `param * throttle` with `param` a `u8` (`docs/ZOO.md` §6.1). So a
    /// mass charge is a uniform cost, and a uniform cost lands hardest on the costliest strategy
    /// — measured, `mass_upkeep` at 8 takes predation from 73 meals to zero. That is the same
    /// result light rivalry produced for the hunter (`docs/ZOO.md` §5.2) and phosphorus scarcity
    /// produced for the predator, which makes it a rule about this engine rather than three
    /// coincidences.
    ///
    /// **Left in and left at zero**, because the instrument is worth having and the diagnosis it
    /// produced is worth more than the dial: the missing term is a *scale economy for eating*,
    /// not a scale penalty for being big.
    pub light_per_perimeter: i32,

    /// Photosynthesis a cell's own footprint admits, per unit of area (`pi * radius^2`, in
    /// squares) at full light, `Q10`. A bound rather than a rate: the chloroplast's capacity is
    /// scaled down to it when it would exceed it.
    ///
    /// A plant is limited by the light that falls on it, and light falls per area. Without this a
    /// chloroplast's output went with the organelle's size and nothing else, so a small cell with a
    /// big chloroplast caught as much light as a large one. With it, what a cell can fix is bounded
    /// by its footprint times the light on it — calibrated so a cell of mass sixty with the
    /// library's param-60 chloroplast sits exactly at its own limit, a young plant of mass thirty
    /// fixes about three fifths of that, and a large mixotroph is never bound.
    ///
    /// `light_per_perimeter` above is the same bound through the skin rather than the face, and was
    /// measured binding at the wrong end; this one binds where it should, on the small. Zero
    /// reproduces the engine before it existed.
    pub light_per_area: i32,

    /// How much light a cell loses to the neighbours pressing on it, `Q10`.
    ///
    /// # Why light has to be rival, and why this is the only shape it can take
    ///
    /// SPEC §17.8 measured that a dense pack has no interior, and named light as one of the
    /// reasons: the plane is prescribed from a closed form every fluid step, a chloroplast reads
    /// the value at its centre square and does not decrement it, so nothing shades anything but a
    /// barrier and absorption is not competed for. Energy input therefore scales with
    /// *population* rather than with area, and a slide has no energy ceiling at all.
    ///
    /// `transport_probe` then ruled out the two obvious fixes. Slowing the fluid produces a real
    /// carbon gradient and does not make the middle of a pack a worse place to be; starving the
    /// waste makes it a *better* one, because respiration exhales what photosynthesis eats and a
    /// crowd is its own atmosphere. The core can only be hostile if something the cells cannot
    /// manufacture runs out there, and light is the only such thing in this world.
    ///
    /// **Per-square rivalry would not do it either.** Cell centres are roughly uniformly dense
    /// inside a pack — hard-sphere packing sees to that — so capping the flux per square bounds
    /// the population without distinguishing core from rind. What separates them is *occlusion*,
    /// and in a slide lit from outside the plane the only thing that can occlude a cell is
    /// another cell lying over it.
    ///
    /// So the measure is `pressure`, which the separation solver already computes and the
    /// snapshot already carries: zero where two cells merely touch, `Q10_ONE` where they are
    /// bottomed out on their cores, summed over contacts. That is an overlap-area proxy, not a
    /// crowding tax — a neighbour resting against you covers none of you and one pressed halfway
    /// through you covers a lot.
    ///
    /// ```text
    ///     effective light = light / (1 + occlusion * pressure)
    /// ```
    ///
    /// Hyperbolic rather than exponential so it is one integer divide, monotone, and asymptotic
    /// rather than reaching zero — a buried cell is dim, never perfectly dark.
    ///
    /// Zero switches it off, which is how every test written before it runs.
    pub light_occlusion: i32,

    /// How much stiffer a fully turgid, thick-walled cell is than a limp one, `Q10`.
    ///
    /// Turgor is currently a bill that buys nothing: `osmotic_upkeep` charges quadratically for
    /// held solute and no mechanism anywhere gives the cell anything back. In a real cell turgor
    /// is *exactly* what makes a walled body rigid — a plant runs five to ten atmospheres of it —
    /// and `docs/STIFFNESS.md` §4 is the design this implements.
    ///
    /// Rigidity is `wall x turgor`, a product rather than a sum: a thick wall with no turgor is
    /// plasmolysed and floppy, and pressure with no wall has nothing to push against. It scales
    /// `neighbours::CORE_PERMILLE` towards 1000 — a rigid cell keeps a larger incompressible core
    /// and is squashed less — and **never below it**, so this can only ever make a cell stiffer
    /// than it is today.
    ///
    /// # What it is being tested for
    ///
    /// `transport_probe::how_dark_does_the_core_have_to_be` found that light occlusion removes the
    /// burial advantage and then stops: pushing it harder does not push further, because a shaded
    /// cell grows less, shrinks, overlaps less and is therefore shaded less. The escape route is
    /// *size*.
    ///
    /// Stiffness closes it, and the reason is worth stating precisely. `pressure` is normalised
    /// against the band between touching and the core, so a rigid cell — whose band is narrow —
    /// reads near-maximum pressure as soon as it is touching at all. **Stiffness turns `pressure`
    /// from a measure of depth into a measure of count**, and a count of neighbours does not fall
    /// when a cell shrinks. Turgor also does not fall when a cell shrinks: `osmotic_load` is the
    /// solute a cell holds and interior capacity does not scale with mass.
    ///
    /// Zero switches it off exactly, which is how every test written before it runs.
    pub rigidity_gain: i32,

    /// Free solute a cell carries for nothing, `Q10`. See [`crate::biology::osmotic_load`].
    ///
    /// Solute in solution pulls water in, the cell swells, and something has to hold it
    /// together; a plant runs five to ten atmospheres of turgor doing exactly this. Below this
    /// much a cell is isotonic and pays nothing. Above it, [`MetabolicRates::osmotic_upkeep`]
    /// charges for the difference.
    ///
    /// Four times [`crate::biology::BASE_INTERIOR_CAPACITY`], and the number is measured rather
    /// than chosen. The danger window for a founding lineage is ticks 400 to 1400 of a growth
    /// slide, where the poorest cell alive has between one and forty ticks of upkeep in hand;
    /// across that whole window the poorest decile by energy carries at most 3.6 capacities of
    /// solute, while the population as a whole is already reaching 12.6. The poor are lean, so
    /// a threshold at four is invisible to every cell that could be killed by it and bites the
    /// hoarders. `gradient_probe::poor_and_full` is the measurement.
    pub osmotic_threshold: i32,

    /// Energy per tick at one whole capacity of solute over the threshold, `Q10`. Quadratic.
    ///
    /// This is the sink §17.7 was looking for, and it is the only shape that can be one. A tax
    /// proportional to throughput — which the engine already levies, at 27% of gross income —
    /// cannot bound what a cell holds, because holdings obey `dS/dt = (1-t)*I - U` and nothing
    /// in that depends on `S`. A charge that scales with `S` puts a fixed point in it.
    ///
    /// It also connects the two halves of the economy. Matter is conserved and can never leave
    /// the world; energy leaves as heat on every conversion. Making held matter *cost energy*
    /// drains the pool that cannot empty into the one that does, which is the thermodynamics
    /// the rest of the engine already runs on rather than a new rule bolted beside it.
    ///
    /// Quadratic so that it is negligible just over the line and severe well past it: at the
    /// default, a cell one capacity over pays a thirty-second of an energy unit a tick — noise
    /// against a working loadout's 0.45 — and one at the measured converged median of ten pays
    /// about a thousand `Q10`, which is more than twice its whole organelle bill.
    ///
    /// Set to zero to switch turgor off, which is how every test written before it runs.
    pub osmotic_upkeep: i32,

    /// Energy a cell may bank for nothing, `Q10`. Above it, it leaks.
    ///
    /// The other half of the storage charge, and the half turgor cannot do. Charging matter and
    /// not energy pushes matter into energy: respiration turns taxed solute into an untaxed
    /// scalar with no ceiling, and measured over 48,000 ticks with turgor alone the energy hoard
    /// went on climbing linearly regardless.
    ///
    /// Absolute rather than a multiple of what the cell spends, for the reason
    /// [`MetabolicRates::metabolic_floor`] is absolute: a reserve proportional to upkeep is a
    /// reserve a cell can enlarge by carrying more machinery, which is one unbounded thing
    /// bought with another.
    ///
    /// Two thousand units, measured. Through the founding race the richest cell alive holds
    /// about 1,670, so nothing in it is touched; a converged pack sits at a median of 4,300 and
    /// climbs into the tens of thousands, so all of that is.
    pub energy_reserve: i32,

    /// Extra reserve a cell earns per whole unit of its own mass, `Q10`. Zero is a flat tank.
    ///
    /// **The one scale economy in this engine that lands on the intermittent feeder rather than
    /// on everyone.** Every other lever tried — light rivalry, phosphorus scarcity, a mass charge
    /// — is a uniform cost, and a uniform cost lands hardest on the costliest strategy, which is
    /// always the heterotroph (`docs/ZOO.md` §5.2, and twice more since). This is the opposite
    /// shape: it is worth nothing to a cell that earns a little every tick and everything to one
    /// that earns a lot, rarely.
    ///
    /// Measured before it was written, which is why it exists. On `predator_introduction.ron`
    /// with an engulfer introduced at t=20,000, the predator lineage sits at **1,012–1,014
    /// permille of `energy_reserve` in every sample** — pinned at the leak threshold, destroying
    /// its surplus every tick — while the prey sit at 48–51 permille. The tank is the predator's
    /// binding store and nothing else's. `tests/storage_binds.rs` holds that reading.
    ///
    /// Its life analogue is not decorative. Reserves scale with mass while metabolic rate scales
    /// with about mass^0.75, so starvation time rises with size: that is why large animals
    /// survive famines that kill small ones, and why an ambush predator can be large and eat
    /// rarely while a shrew must eat constantly.
    ///
    /// # Measured, and it stays at zero
    ///
    /// It appeared to work and it was a confound. On a settled slide it took the engulfer from
    /// 678 cells to 1,337 by t=110,000 — but by way of a **forty-thousand-tick dormancy** at
    /// exactly the founder count, which `tests/why_they_sit_still.rs` then showed was the
    /// [`MetabolicRates::catabolism_rate`] trap: a richer cell can afford to grow flat out,
    /// reaches its pressure-limited maximum sooner, and a cell too big to divide had no way back
    /// down. The tank was not helping the predator eat, it was changing how fast it got stuck.
    ///
    /// With the trap open the ordering reverses. Same slide, t=60,000, four arms:
    ///
    /// ```text
    ///   flat tank, no catabolism      93
    ///   scaled tank, no catabolism    15
    ///   flat tank, catabolism        543
    ///   scaled tank, catabolism      266
    /// ```
    ///
    /// So a mass-scaled reserve is **worse than a flat one** once a cell can shrink — it is
    /// still buying growth the cell cannot spend. Left in and left at zero: the instrument
    /// earned its keep by finding the trap, and the reading it produced is the argument against
    /// switching it on.
    pub reserve_per_mass: i32,

    /// Fraction of the excess over the reserve that leaks away each tick, `Q10`.
    ///
    /// Proton leak, futile cycling, and the uncoupling protein whose only job is to short the
    /// gradient and make heat — waste is standard equipment in a real cell, not a failure mode,
    /// and this is that. It dissipates through the ledger like every other loss, so the energy
    /// leaves the world rather than moving within it.
    ///
    /// Proportional and linear, which is a deliberate difference from turgor's quadratic and
    /// buys a property worth having: clamped at `Q10_ONE`, the charge can never exceed the
    /// excess it is charged on, so a cell that pays it is left holding exactly the reserve and
    /// **this mechanism cannot starve anything**. It is a leak, not a ceiling. What it does is
    /// put a fixed point where there was none — holdings relax to
    /// `reserve + (income - upkeep) / leak` instead of climbing forever.
    ///
    /// Set to zero to switch it off, which is how every test written before it runs.
    pub energy_leak: i32,
}

impl Default for MetabolicRates {
    fn default() -> Self {
        MetabolicRates {
            photosynthesis_efficiency: Q10_ONE / 2,
            respiration_efficiency: Q10_ONE * 3 / 4,
            reactive_fraction: Q10_ONE / 24,
            // Halved for tempo — see the module note on the k=2 pass. Efficiencies,
            // `reactive_fraction` and `latent_per_substrate` are *fractions and conversions*
            // rather than rates, so they are untouched: halving a fraction changes the economy,
            // halving a rate changes only how many ticks it takes.
            // Economy 2: doubled, for the mitochondrion — the chloroplast has its own rate below
            // and kept it. A param-50 mitochondrion can now burn more than a param-60 chloroplast
            // fixes, so a lit cell is limited by its light rather than by its engine, and the
            // spare capacity is something only food can fill. Taking light *away* to make the
            // same gap was measured first and emptied the dim worlds (`docs/ECONOMY.md` §20).
            throughput_per_param: Q10_ONE / 16,
            photosynthesis_per_param: Q10_ONE / 32,
            latent_per_substrate: 64,
            // Halved, and this is the one that sets the pace. Measured before the change: a cell
            // sits at about 55 units of mass, division halves it, and regrowing at 0.25 a tick is
            // ~110 of the ~250 ticks a generation takes. Energy is *not* the constraint — a cell
            // earns roughly twenty times a division's cost over one generation and banks the
            // rest, reaching 91% of `energy_reserve` at equilibrium.
            growth_rate: q10(1) / 8,
            // The same threshold division uses, because it is the same question.
            growth_pressure: q10(1),
            // **Off, on the measurement, and the measurement is the interesting part.**
            //
            // It shipped on for one afternoon on the strength of a real number — an introduced
            // engulfer going from 93 cells to 543 by t=60,000 — and the number did not mean what
            // it looked like. Two things came out of floor-fitting it:
            //
            // * **Unfloored it melts the slide.** A wedged cell that may shrink without limit
            //   never stops, because `pressure` is a statement about its neighbours and they are
            //   still there. On a quiet soup with nothing hunting anything, `q10(1)/4` took the
            //   median cell from mass 59 to 16 and `q10(1)` took it to 4. That is the same "more,
            //   smaller cells" failure that thinning the structural carbon produces.
            // * **Floored, it does almost nothing for a predator.** Held at the mass its membrane
            //   is built for, the engulfer never catabolises at all — its wall is param 200 and it
            //   sits at 183 — and the predator gain falls from 543 to 122. So the 543 was the
            //   *prey* shrinking and opening space, not the predator escaping anything.
            //
            // Which means this is not the fix for the trap `tests/why_they_sit_still.rs` found.
            // A cell wedged at mass 183 with a divide threshold of 140 is not too big to divide
            // for want of being smaller — `pressure` counts neighbours, and shrinking does not
            // remove them. The fix that would is `BiologyConfig::split_pressure` reading a cell's
            // size, so that a body large relative to what surrounds it can displace it.
            //
            // Kept because a one-way growth mechanism is still wrong and a scenario about being
            // crushed should be able to ask for this. Not a default, on the evidence.
            catabolism_rate: 0,
            fixation_inhibition: q10(4),
            // Eight energy for one of nitrogen, against a mitochondrion recovering roughly one
            // per unit of substrate. Fixing is the dearest thing a cell can do.
            fixation_energy: q10(8),
            denitrification_rate: 0,
            denitrification_oxidant: q10(2),
            toxicity_threshold: q10(8),
            // Halved with `background_damage`, so the ratio between them — which is what decides
            // whether a cell can out-mend its own poison — is exactly what it was, and only the
            // number of ticks it takes changes.
            repair_per_tick: 50,
            // Chosen by measurement, in a soup at 40,000 ticks. The first value tried was 64,
            // which cost half a unit of energy a tick against an idle cell's income of about
            // 240 — noise, and every cell mended itself completely forever.
            //
            //   cost      population   inert   working
            //   none           4,615     56%     2,021
            //   64             3,547     49%     1,804
            //   q10(8)         4,764     40%     2,822
            //   q10(24)        1,628     37%     1,020
            //
            // `q10(8)` is the only one that buys anything. It cuts the inert share from 56% to
            // 40% while leaving the carrying capacity alone and raising the number of *working*
            // cells by 40% — the tax falls on the cells that were not earning. `q10(24)` buys
            // three more points of inert share for two thirds of the population, which is a
            // cull wearing a nudge's clothes.
            repair_energy_per_unit: q10(8),
            // Slow. A membrane at `param 24` tolerates 24 units of damage, so an unrepaired
            // cell fails after roughly 24 * 1024 / 4 = 6,000 ticks — thousands, as intended,
            // and far longer for anything that can pay to keep up.
            //
            // Halved for tempo, and this is the rate with the least room left: four is two more
            // halvings from doing nothing at all. Any further tempo pass has to raise the
            // membrane's damage *tolerance* instead, which is a stock and has room to spare.
            background_damage: 4,
            senescence: 0,
            // Economy 4. The longest lifespan that still ends the cells nothing else could: at
            // 40,000 ticks the marbles and the short night, frozen under every earlier economy,
            // turn over at 38–50 deaths per million cell-ticks. At 24,000 it also emptied
            // `seasons`. It costs `the_scattering`, whose cells at its light cliff divide less
            // than once a lifetime (`docs/ECONOMY.md` §22).
            lifespan: 40_000,
            // About the same again as a bare membrane's own upkeep, so merely existing costs
            // roughly twice what it did and a working cell barely feels it.
            //
            // Halved, with the catalogue's upkeep column and the income that pays for both.
            metabolic_floor: Q10_ONE / 64,
            // Both off, so every world and every acceptance result predating them is unchanged.
            // `docs/ZOO.md` §2 is right that landing a mechanism defaulted to zero is how the
            // library ended up a monoculture, and these two are exactly the shape it warns
            // about — but a default has to be chosen on evidence, and the evidence is what
            // `tests/size_tradeoff.rs` is for.
            mass_upkeep: 0,
            light_per_perimeter: 0,
            // Economy 5: a plant is limited by the light that falls on its area. At 640 a cell of
            // mass forty or more with the library's param-60 chloroplast is never bound, and a
            // young plant of mass thirty fixes four fifths of what its chloroplast could. At 480 —
            // binding on every plant below mass sixty — it emptied the dim worlds
            // (`docs/ECONOMY.md` §22.6).
            light_per_area: 640,
            // Set from `transport_probe::how_dark_does_the_core_have_to_be`. See the field.
            light_occlusion: 0,
            rigidity_gain: 0,
            // Measured: see the field docs. Four capacities is above everything the founding
            // race carries and below where a converged pack sits.
            osmotic_threshold: 4 * crate::biology::BASE_INTERIOR_CAPACITY,
            // The same as the metabolic floor, so one capacity over the line costs about what
            // being alive costs and four capacities over costs sixteen times that. Halved with
            // it, which keeps that sentence true.
            osmotic_upkeep: Q10_ONE / 64,
            // Measured: above everything the founding race banks, below where a pack converges.
            energy_reserve: q10(2000),
            // Off, pending the measurement in `tests/sporadic_meals.rs`. The predator is
            // energy-*saturated* on a settled slide rather than hungry, so a bigger tank can
            // only matter where meals are actually sporadic, and that is the regime to prove it
            // in before it becomes a default.
            reserve_per_mass: 0,
            // A time constant of sixty-four ticks: fast enough to bind, slow enough that it is
            // a leak rather than a cliff.
            energy_leak: Q10_ONE / 64,
        }
    }
}

/// The wear a cell of `age` takes on top of [`MetabolicRates::background_damage`], `Q10` damage
/// per tick. Zero at birth, growing linearly with age at [`MetabolicRates::senescence`].
#[must_use]
pub fn senescent_wear(rates: &MetabolicRates, age: u32) -> i32 {
    let wear = i64::from(rates.background_damage.max(0));
    let grows = i64::from(rates.senescence.max(0));
    ((wear * i64::from(age) * grows) >> 20).clamp(0, i64::from(i32::MAX)) as i32
}

/// The light actually reaching a cell, after the neighbours lying over it.
///
/// `light / (1 + occlusion * pressure)`, in integers, saturating. Returns the incident light
/// unchanged when occlusion is zero or nothing is pressing, so a lone cell on an empty slide is
/// unaffected by construction rather than by calibration.
#[must_use]
pub fn shaded(incident: i32, pressure: i32, rates: &MetabolicRates) -> i32 {
    if rates.light_occlusion <= 0 || pressure <= 0 || incident <= 0 {
        return incident;
    }
    let shade = (rates.light_occlusion as i64 * pressure as i64) / Q10_ONE as i64;
    let denom = (Q10_ONE as i64).saturating_add(shade).max(1);
    ((incident as i64 * Q10_ONE as i64) / denom).clamp(0, incident as i64) as i32
}

/// Energy a cell loses this tick for banking more than it is allowed to, `Q10`.
///
/// Linear in the excess and clamped so the rate cannot exceed one, which together mean the
/// charge is never larger than the excess itself: a cell that pays it is left holding the
/// reserve. Nothing here can starve anything, by construction rather than by calibration.
#[must_use]
pub fn leak_cost(rates: &MetabolicRates, energy: i32) -> i32 {
    leak_cost_against(rates, energy, rates.energy_reserve)
}

/// What one cell's reserve actually is, given how much of it there is.
///
/// [`MetabolicRates::reserve_per_mass`] at zero returns the flat `energy_reserve`, which is what
/// every world before it had.
#[must_use]
pub fn reserve_for(rates: &MetabolicRates, mass: i32) -> i32 {
    if rates.reserve_per_mass <= 0 {
        return rates.energy_reserve;
    }
    let held = (mass / Q10_ONE).max(0);
    rates
        .energy_reserve
        .saturating_add(rates.reserve_per_mass.saturating_mul(held))
}

/// The leak, charged against a reserve the caller has already worked out.
#[must_use]
pub fn leak_cost_against(rates: &MetabolicRates, energy: i32, reserve: i32) -> i32 {
    if rates.energy_leak <= 0 {
        return 0;
    }
    let excess = energy.saturating_sub(reserve.max(0));
    if excess <= 0 {
        return 0;
    }
    let rate = rates.energy_leak.clamp(0, Q10_ONE) as i64;
    ((excess as i64 * rate) / Q10_ONE as i64).clamp(0, i32::MAX as i64) as i32
}

/// Energy a cell pays this tick to hold the solute it is carrying, `Q10`.
///
/// Quadratic in whole capacities over [`MetabolicRates::osmotic_threshold`], so the charge rises
/// far faster than the load does and there is a definite level a lineage cannot profitably hold
/// past. Integer throughout, and every step is bounded: `ratio` is clamped before it is squared,
/// which is overflow hygiene rather than a design ceiling — sixty-four capacities over the
/// threshold already charges four thousand times the unit rate, and nothing survives to reach it.
#[must_use]
pub fn turgor_cost(rates: &MetabolicRates, load: i64) -> i32 {
    if rates.osmotic_upkeep <= 0 {
        return 0;
    }
    let excess = load.saturating_sub(rates.osmotic_threshold.max(0) as i64);
    if excess <= 0 {
        return 0;
    }
    const UNIT: i64 = crate::biology::BASE_INTERIOR_CAPACITY as i64;
    const MAX_RATIO: i64 = 64 * Q10_ONE as i64;
    let ratio = (excess.saturating_mul(Q10_ONE as i64) / UNIT).clamp(0, MAX_RATIO);
    let once = (rates.osmotic_upkeep as i64).saturating_mul(ratio) / Q10_ONE as i64;
    let twice = once.saturating_mul(ratio) / Q10_ONE as i64;
    twice.clamp(0, i32::MAX as i64) as i32
}

/// Everything the metabolic step needs that is not the world itself.
#[derive(Clone, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Metabolism {
    pub rates: MetabolicRates,
    pub catalogue: OrganelleCatalogue,
}

/// What one tick of metabolism did, for the metrics of SPEC §13.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct MetabolicReport {
    /// Light energy absorbed by chloroplasts.
    pub absorbed: i64,
    /// Energy dissipated as heat: conversion losses plus upkeep.
    pub dissipated: i64,
    /// Matter photosynthesised, `Q10`.
    pub fixed: i64,
    /// Matter respired, `Q10`.
    pub burned: i64,
    /// Reactive byproduct made by respiration, `Q10`.
    pub reactive: i64,
    /// Matter that decayed from one species into another, `Q10`.
    pub decayed: i64,
    /// Structural matter moved from cytoplasm into body, `Q10`.
    pub grown: i64,
    /// Structural matter moved the other way, out of the body of a wedged cell, `Q10`.
    ///
    /// Reported beside `grown` rather than netted against it, because the two say different
    /// things about a slide: growth is a population investing, catabolism is one that has run
    /// out of room and is giving volume back. See [`MetabolicRates::catabolism_rate`].
    pub catabolised: i64,
    /// Cells whose energy ran out this tick.
    pub starved: u32,
    /// Cells whose membrane failed under toxic damage this tick.
    pub poisoned: u32,
    /// Damage inflicted by toxins this tick, `Q10`.
    pub damage: i64,
}

impl MetabolicReport {
    /// Add another report's counters into this one.
    ///
    /// Every field is a running total, so the merge order cannot be observed — which is what
    /// lets `step` accumulate one of these per worker.
    fn merge(&mut self, other: &MetabolicReport) {
        self.absorbed = self.absorbed.saturating_add(other.absorbed);
        self.dissipated = self.dissipated.saturating_add(other.dissipated);
        self.fixed = self.fixed.saturating_add(other.fixed);
        self.burned = self.burned.saturating_add(other.burned);
        self.reactive = self.reactive.saturating_add(other.reactive);
        self.decayed = self.decayed.saturating_add(other.decayed);
        self.grown = self.grown.saturating_add(other.grown);
        self.starved = self.starved.saturating_add(other.starved);
        self.poisoned = self.poisoned.saturating_add(other.poisoned);
        self.damage = self.damage.saturating_add(other.damage);
    }
}

impl Metabolism {
    /// The latent energy of a quantity of one chemical.
    #[inline]
    #[must_use]
    pub fn latent(&self, chem: &ChemTable, chemical: usize, quantity: i64) -> i64 {
        let per = self.latent_of(chem, chemical) as i64;
        (quantity * per) / Q10_ONE as i64
    }

    #[inline]
    /// Latent energy per unit of one chemical.
    ///
    /// Per chemical rather than per world since M10.3: with several pathways there are several
    /// substrates, and lipid at 1536 is worth more than sugar at 1024 — which is the whole
    /// point of there being a choice.
    fn latent_of(&self, chem: &ChemTable, chemical: usize) -> i32 {
        let from_table = chem.get(chemical).energy_yield;
        if from_table > 0 {
            from_table
        } else {
            self.rates.latent_per_substrate
        }
    }

    /// The energy latent in `quantity` of chemical `c`, or zero if nothing metabolises it.
    ///
    /// The single-parcel counterpart of [`recompute_stored`], and it has to agree with it
    /// exactly: `recompute_stored` counts each *distinct* pathway substrate, so a chemical
    /// outside that set carries no energy however much of it moves, and one inside it carries
    /// precisely this much. Matter crossing the boundary of the slide is weighed with this, so
    /// that I5 stays an identity rather than becoming an estimate.
    #[must_use]
    pub(crate) fn latent_in(&self, chem: &ChemTable, c: usize, quantity: i64) -> i64 {
        let c = c % CHEM_COUNT;
        if quantity == 0 || !self.catalogue.metabolism.substrates().contains(&c) {
            return 0;
        }
        (quantity * self.latent_of(chem, c) as i64) / Q10_ONE as i64
    }

    /// Run one tick of metabolism over the whole population.
    ///
    /// Cells are visited in slot order, which is id order (I6). Nothing here depends on how
    /// the work is scheduled because nothing here is scheduled — metabolism is part of
    /// resolve, and resolve is sequential by design.
    /// Work out every cell's photosynthetic and respiratory capacity, in parallel.
    ///
    /// Both are pure functions of a cell's *own* organelle slots and the configured rates: they
    /// read no other cell, no substrate square and no accumulator, and they write nothing. That
    /// is what makes them safe to lift out of the sequential loop, and they are worth lifting —
    /// each is a scan of all sixteen slots and each cell does two of them, which measured at
    /// **43% of `step`** on the fifty-thousand-cell bench (9.23 ms against 5.25 ms with the scans
    /// stubbed out).
    ///
    /// The rest of `step` stays sequential and has to: it charges the energy ledger, and
    /// `Ledger::dissipate` clamps each request against the energy still on the books, so what a
    /// cell is charged depends on what every cell before it was charged. That ordering is part of
    /// the conservation guarantee (I5) rather than an implementation detail, and it is not
    /// something a parallel loop can reproduce.
    fn capacities_into(&self, cells: &CellArena, into: &mut Vec<Capacities>) {
        into.clear();
        into.resize(cells.capacity(), Capacities::default());
        into.par_iter_mut().enumerate().for_each(|(i, slot)| {
            if !cells.occupied(i) {
                return;
            }
            slot.photosynthesis = self.capacity_by_pathway(cells, i, OrganelleType::Chloroplast);
            // What the cell's boundary can admit, shared across whatever pathways it runs.
            // See `MetabolicRates::light_per_perimeter`: a bound rather than a rate, so a cell
            // whose machinery is already smaller than its skin is unaffected and only the ones
            // that have outgrown their own surface are charged for it.
            if self.rates.light_per_perimeter > 0 {
                let perimeter = crate::fixed::q10_scale(
                    crate::biology::radius(cells, i),
                    // 2*pi in Q10, near enough: 6.2832 * 1024 = 6434.
                    6434,
                );
                let admitted = crate::fixed::q10_scale(perimeter, self.rates.light_per_perimeter);
                let wanted: i32 = slot.photosynthesis.iter().copied().fold(0, i32::saturating_add);
                if wanted > admitted && wanted > 0 {
                    for p in &mut slot.photosynthesis {
                        // Scaled rather than clamped, so a cell running two pathways keeps the
                        // proportion between them and only the total is bounded.
                        *p = ((*p as i64 * admitted as i64) / wanted as i64) as i32;
                    }
                }
            }
            // See `MetabolicRates::light_per_area`: the same kind of bound, through the cell's
            // footprint — what can fall on it.
            if self.rates.light_per_area > 0 {
                let r = crate::biology::radius(cells, i);
                // pi in Q10: 3.1416 * 1024 = 3217.
                let area = crate::fixed::q10_scale(crate::fixed::q10_scale(r, r), 3217);
                let admitted = crate::fixed::q10_scale(area, self.rates.light_per_area);
                let wanted: i32 = slot.photosynthesis.iter().copied().fold(0, i32::saturating_add);
                if wanted > admitted && wanted > 0 {
                    for p in &mut slot.photosynthesis {
                        *p = ((*p as i64 * admitted as i64) / wanted as i64) as i32;
                    }
                }
            }
            slot.chemosynthesis = self.capacity_by_pathway(cells, i, OrganelleType::Chemosynth);
            slot.respiration = self.capacity_by_pathway(cells, i, OrganelleType::Mitochondrion);
            slot.upkeep = self.catalogue.upkeep(cells.slots(i));
            // The other half of the trade-off, and it belongs here rather than in the sequential
            // loop for the same reason the loadout upkeep does: mass does not change between
            // this pass and the upkeep block. Growth and division both run later in the tick.
            if self.rates.mass_upkeep > 0 {
                let held = (cells.mass[i] / Q10_ONE).max(0);
                slot.upkeep = slot
                    .upkeep
                    .saturating_add(self.rates.mass_upkeep.saturating_mul(held));
            }
            slot.reserve = reserve_for(&self.rates, cells.mass[i]);
            slot.catalase = crate::ecology::digestive_capacity_by_pathway(cells, i);
            slot.sequestered = crate::biology::sequestered(cells.slots(i));
        });
    }

    // Eight, and each one is a distinct thing the metabolism needs: the cells it changes, the
    // three read-only tables it consults, the two accumulators it reports through, the pressure
    // it reads, and its own scratch. Bundling them would name the bundle after nothing.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &self,
        cells: &mut CellArena,
        substrate: &Substrate,
        chem: &ChemTable,
        ledger: &mut Ledger,
        starving: &mut Vec<crate::cell::CellId>,
        pressure: &[i32],
        capacities: &mut Vec<Capacities>,
    ) -> MetabolicReport {
        let m = self.catalogue.metabolism;
        let mut report = MetabolicReport::default();

        // Which chemicals are poisonous, worked out once for the tick rather than once per cell.
        //
        // The toxicity block below used to walk all sixteen interior slots and ask the chemical
        // table about each. The default table has **one** toxic species —
        // `chem::tests` asserts exactly that — so fifteen sixteenths of that walk found nothing,
        // fifty thousand times a tick.
        //
        // Bit-exact: built in ascending chemical index, which is the order the enumerate() it
        // replaces visited them in, and `inflicted` accumulates with `saturating_add`, which is
        // order-sensitive in general and therefore only safe because the order is preserved.
        // A fixed array rather than a `Vec`: this runs every tick and there is no reason to
        // reach the allocator sixty times a second for at most sixteen pairs.
        let mut toxic_buf = [(0usize, 0i32); CHEM_COUNT];
        let mut toxic_len = 0usize;
        for (c, d) in chem.all().iter().enumerate() {
            if d.toxicity > 0 && toxic_len < CHEM_COUNT {
                toxic_buf[toxic_len] = (c, d.toxicity);
                toxic_len = toxic_len.saturating_add(1);
            }
        }
        let toxic = &toxic_buf[..toxic_len];

        // --- construction: an organelle takes time before it works ---
        //
        // SPEC §6.2: organelles take time to construct and a partially built one is inert. This
        // is where that time passes. Without it every organelle a cell ever built would stay
        // inert forever, which looks exactly like a metabolism that does not work.
        //
        // Its own pass, ahead of the scans below, and that ordering is the whole of it.
        // `Organelle::is_active` is `is_present() && remaining_build == 0`, so an organelle whose
        // last build tick is this one becomes active *during* this tick — it did when this block
        // sat immediately above the scans inside the loop, and it has to go on doing so. Lifting
        // the scans out without lifting this would have delayed every newly finished organelle by
        // a tick, which is a real change to the biology and not an optimisation.
        //
        // Per cell and independent of every other, so moving it is exact.
        for i in 0..cells.capacity() {
            if !cells.occupied(i) {
                continue;
            }
            for o in cells.slots_mut(i) {
                if o.remaining_build > 0 {
                    o.remaining_build = o.remaining_build.saturating_sub(1);
                }
            }
        }

        // The organelle scans, for every cell at once. See `capacities_into` for why these and
        // only these, and why they can be lifted at all.
        self.capacities_into(cells, capacities);

        // Indexed rather than iterated, and `capacities` is indexed alongside: the loop walks
        // arena *slots*, most of which are occupied and some of which are holes, and every array
        // it touches is keyed by that slot number.
        // --- the cells, in parallel ---
        //
        // Every cell's metabolism reads the substrate and its own state and writes only its own
        // state, so the loop was sequential for one reason: the ledger. See `settle` below.
        //
        // The arena is split by taking the six field vectors this phase writes out of it, which
        // leaves the rest borrowable as `&CellArena` for the things it only reads — occupancy,
        // ids, slots and positions. The same move `biology::execute` makes, and the only one
        // available: `mm-core` forbids unsafe, so disjoint mutable access to arena fields has to
        // come from the type system rather than from pointer arithmetic.
        let mut cyto = std::mem::take(&mut cells.interior);
        let mut mass = std::mem::take(&mut cells.mass);
        let mut energy = std::mem::take(&mut cells.energy);
        let mut damage = std::mem::take(&mut cells.damage);
        let mut age = std::mem::take(&mut cells.age);
        let mut emission = std::mem::take(&mut cells.emission);
        let arena: &CellArena = cells;

        // Chunked rather than per-cell so that each worker amortises its ledger and its report
        // over a run of cells, and so that `starving` comes back in slot order by construction:
        // chunks are contiguous ascending ranges, so concatenating them in chunk order is slot
        // order, which is what rule 6 asks of a list that feeds `apply_deaths`.
        let chunk = CELLS_PER_TASK;
        let mut parts: Vec<Part> = cyto
            .par_chunks_mut(chunk * CHEM_COUNT)
            .zip(mass.par_chunks_mut(chunk))
            .zip(energy.par_chunks_mut(chunk))
            .zip(damage.par_chunks_mut(chunk))
            .zip(age.par_chunks_mut(chunk))
            .zip(emission.par_chunks_mut(chunk))
            .enumerate()
            .map(
                |(c, (((((cyto, mass), energy), damage), age), emission))| {
                    let base = c * chunk;
                    let mut part = Part::default();
                    for j in 0..mass.len() {
                        let i = base + j;
                        if !arena.occupied(i) {
                            continue;
                        }
                        let light = {
                            let sq = substrate.index(
                                arena.x[i] >> crate::fixed::POS_BITS,
                                arena.y[i] >> crate::fixed::POS_BITS,
                            );
                            let incident = substrate.light().get(sq).copied().unwrap_or(0);
                            // Shaded by whatever is lying on top of this cell. See
                            // `MetabolicRates::light_occlusion` for why this is the only form
                            // light rivalry can take on a slide lit from outside the plane, and
                            // why the measure is `pressure` rather than a count of neighbours.
                            let outside =
                                shaded(incident, pressure.get(i).copied().unwrap_or(0), &self.rates);
                            // And shaded again by the cell's own shell, which is opaque. The
                            // fraction of the body behind mineral is the fraction of the light
                            // that never reaches a chloroplast, so armour and photosynthesis are
                            // rival on one control word — which is what stops a shell being an
                            // upgrade every lineage grows and makes it a choice about what kind
                            // of living this cell intends to make.
                            crate::fixed::q10_scale(
                                outside,
                                crate::organelle::shell_admits(crate::organelle::shell_cover(
                                    arena, i,
                                )),
                            )
                        };
                        let Some(caps) = capacities.get(i) else {
                            continue;
                        };
                        let from = j * CHEM_COUNT;
                        let Some(cell_cyto) = cyto.get_mut(from..from + CHEM_COUNT) else {
                            continue;
                        };
                        let fate = self.cell_step(
                            m,
                            chem,
                            toxic,
                            caps,
                            arena.slots(i),
                            light,
                            pressure.get(i).copied().unwrap_or(0),
                            cell_cyto,
                            &mut mass[j],
                            &mut energy[j],
                            &mut damage[j],
                            &mut age[j],
                            &mut emission[j],
                            &mut part.ledger,
                            &mut part.report,
                        );
                        part.dissipate = part.dissipate.saturating_add(fate.dissipate);
                        if fate.poisoned || fate.starved {
                            part.starving.push(arena.id_at(i));
                        }
                    }
                    part
                },
            )
            .collect();

        cells.interior = cyto;
        cells.mass = mass;
        cells.energy = energy;
        cells.damage = damage;
        cells.age = age;
        cells.emission = emission;

        // --- settle, in slot order ---
        //
        // Everything above accumulated into a ledger of its own starting from `default()`, so
        // what each worker holds is a delta and `Ledger::merge` adds them back. Integer addition
        // is associative, so the merge order cannot be observed.
        //
        // Dissipation is the exception and the reason this phase was sequential.
        // `Ledger::dissipate` clamps against the live `energy_stored`, so its result depends on
        // how much has already been spent this tick — a per-worker ledger starting at zero would
        // dissipate nothing, and one seeded with the world total would let every worker spend the
        // whole world's energy. So the workers record what they *asked* to dissipate and it is
        // settled once, here.
        //
        // That is exact whenever the tick's total request does not exceed the energy stored
        // before it: no clamp can bind at any point in the sequence, because at every prefix the
        // stored energy is at least the sum of what remains to be asked for, and absorption only
        // adds. Below that line the split between `energy_out` and `energy_stored` can differ
        // from what the sequential order would have produced — but only in a world whose entire
        // standing energy is less than one tick of its own upkeep, which is a world in the act of
        // dying, and I5 still holds exactly either way because `take_energy` moves what it
        // reports whatever it clamps to.
        let mut requested = 0i64;
        for part in &parts {
            ledger.merge(&part.ledger);
            requested = requested.saturating_add(part.dissipate);
            report.merge(&part.report);
        }
        debug_assert!(
            requested <= ledger.energy_stored().saturating_add(requested),
            "dissipation accounting went backwards"
        );
        report.dissipated = report
            .dissipated
            .saturating_add(ledger.dissipate(requested));
        for part in &mut parts {
            starving.append(&mut part.starving);
        }

        report
    }

    /// One cell's metabolism, reading the world and writing only itself.
    ///
    /// Split out of [`MetabolismConfig::step`] so that the loop over cells can run on every
    /// core. Everything it touches is either shared and read-only — the chemical table, the
    /// pathway set, this cell's organelle slots — or exclusively this cell's, which is what
    /// makes the split legal at all.
    ///
    /// The two things it cannot do for itself come back in [`CellFate`]: it records what it
    /// asked to dissipate rather than dissipating it, because that clamps against a global
    /// total, and it flags starvation rather than pushing an id, because the list has to end up
    /// in slot order.
    #[allow(clippy::too_many_arguments)]
    fn cell_step(
        &self,
        m: MetabolicChemistry,
        chem: &ChemTable,
        toxic: &[(usize, i32)],
        caps: &Capacities,
        slots: &[crate::organelle::Organelle],
        light: i32,
        pressure: i32,
        cyto: &mut [i32],
        mass: &mut i32,
        energy: &mut i32,
        damage: &mut i32,
        age: &mut u32,
        emission: &mut [i32; crate::organelle::OrganelleType::EM_BANDS],
        ledger: &mut Ledger,
        report: &mut MetabolicReport,
    ) -> CellFate {
        let mut fate = CellFate::default();
        // --- photosynthesis: 2 waste + light -> substrate + oxidant ---
        //
        // Once per pathway that this cell has a chloroplast on. A cell with two
        // chloroplasts set to different reactions runs both, which is what makes a
        // generalist possible and expensive at the same time.
        if light > 0 {
            let by_pathway = (*caps).photosynthesis;
            for (n, &capacity) in by_pathway.iter().enumerate() {
                if capacity <= 0 {
                    continue;
                }
                let Some(p) = m.pathways.get(n) else {
                    continue;
                };
                let latent_per_unit = self.latent_of(chem, p.substrate);
                // Bounded by machinery, by the waste on hand, and by the light falling on
                // it. Two units of waste make one of substrate and one of oxidant.
                let waste_available = (&*cyto)[p.waste];
                let by_light = q10_scale(capacity, light);
                let pairs = by_light.min(waste_available / 2).max(0);
                if pairs <= 0 {
                    continue;
                }
                let gained_latent = (pairs as i64 * latent_per_unit as i64) / Q10_ONE as i64;
                // The light it took to bank that much, plus what was lost as heat.
                let absorbed = if self.rates.photosynthesis_efficiency > 0 {
                    (gained_latent * Q10_ONE as i64)
                        / self.rates.photosynthesis_efficiency as i64
                } else {
                    gained_latent
                };
                let interior = &mut *cyto;
                interior[p.waste] = interior[p.waste].saturating_sub(pairs * 2);
                interior[p.substrate] = interior[p.substrate].saturating_add(pairs);
                interior[p.oxidant] = interior[p.oxidant].saturating_add(pairs);
                // Two units of waste became one of substrate and one of oxidant. Reported
                // rather than done silently: an unaccounted transmutation is
                // indistinguishable from a conservation bug (I4).
                ledger.convert(p.waste, p.substrate, pairs as i64);
                ledger.convert(p.waste, p.oxidant, pairs as i64);

                ledger.absorb(absorbed);
                let waste_heat = absorbed.saturating_sub(gained_latent);
                fate.dissipate = fate.dissipate.saturating_add((waste_heat).max(0));
                report.absorbed += absorbed;
                report.fixed += pairs as i64;
            }
        }

        // --- nitrogen fixation: the inert pool -> the usable one, at a price ---
        //
        // The mitochondrion's pair, and the pairing is the point: one engine needs oxygen and the
        // other is stopped by it. That antagonism is what makes an anoxic corner a place worth
        // being, gives the shell's impermeability a second job, and puts two ways of making a
        // living in competition for the same slot.
        //
        // # This used to run backwards
        //
        // Until ISA 11 it spent nitrogen to make *carbon* — a monomer transmutation, so nitrogen
        // was a second carbon source that happened to be oxygen-inhibited, and it never entered a
        // body as nitrogen at all. Real fixation costs energy to make nitrogen *available*; it
        // does not turn nitrogen into something else. The shape was wrong in the one way that
        // mattered, because a chemical that can be converted into the thing everything needs is a
        // substrate with a bad exchange rate, not a requirement. Requirements have to be
        // irreducible or they do not bind.
        //
        // So it is now a conversion between the two nitrogen pools, both on the slide: inert
        // dinitrogen into the bioavailable monomer the catalogue's recipes are costed in. Matter
        // is conserved to the unit and the ledger is told, because the alternative — an organelle
        // calling `record_injected` against an off-plane reservoir — is a tap, and a closed world
        // with a tap is a flow reactor. See `chem::DINITROGEN`.
        //
        // Inhibition is by the pathway's oxidant, read from the cell's own cytoplasm rather than
        // from the water, because it is the enzyme that is poisoned and the enzyme is inside.
        {
            let inert = crate::chem::DINITROGEN % CHEM_COUNT;
            let usable = crate::organelle::NITROGEN % CHEM_COUNT;
            let oxidant = m.primary().oxidant % CHEM_COUNT;
            if inert != usable {
                let capacity = crate::biology::fixation_capacity(slots);
                if capacity > 0 {
                    // Full rate in clean water, nothing at all once the oxidant is thick. A
                    // fraction rather than a threshold, so there is a gradient to climb.
                    let poison = (&*cyto)[oxidant].max(0);
                    let clear = Q10_ONE
                        .saturating_sub(
                            ((poison as i64 * Q10_ONE as i64)
                                / self.rates.fixation_inhibition.max(1) as i64)
                                .min(Q10_ONE as i64) as i32,
                        )
                        .max(0);
                    let want = q10_scale(capacity, clear).min((&*cyto)[inert]).max(0);
                    // And what it can pay for. Bounded by the energy on hand rather than allowed
                    // to run the cell negative — a diazotroph that cannot afford the bond simply
                    // fixes less of it, which is the gradient version of "fixing is expensive".
                    let price = self.rates.fixation_energy.max(1);
                    let affordable = (((*energy).max(0) as i64 * Q10_ONE as i64)
                        / price as i64)
                        .min(want as i64) as i32;
                    let moved = affordable.max(0);
                    if moved > 0 {
                        let cost = q10_scale(moved, price);
                        let interior = &mut *cyto;
                        interior[inert] = interior[inert].saturating_sub(moved);
                        interior[usable] = interior[usable].saturating_add(moved);
                        ledger.convert(inert, usable, moved as i64);
                        *energy = energy.saturating_sub(cost);
                        report.dissipated = report.dissipated.saturating_add(cost as i64);
                        report.fixed += moved as i64;
                    }
                }
            }
        }

        // --- chemosynthesis: 2 waste + reducer -> substrate + oxidant + waste ---
        //
        // The chloroplast's reaction with a mineral where the light was. It is the one way of
        // making a living in this engine that does not need the light field at all, which is what
        // `the_vent` and `the_black_smoker` were written for and had nothing to express.
        //
        // The reducer is *pathway 2's substrate* — sulphide in the default table — and it is
        // consumed rather than merely enabling: light is free and a mineral is not, so where a
        // chloroplast is bounded by how bright it is here, a granule is bounded by how much
        // reduced chemistry is welling up. The reducer becomes waste, so the books balance
        // exactly and the ledger is told; the *net* reaction is one waste and one reducer for one
        // substrate and one oxidant.
        //
        // Which makes the pair a genuine choice rather than a ranking: a chloroplast is free to
        // run and useless in the dark, a granule costs matter every tick and does not care.
        {
            let reducer = m.pathway(2).substrate % CHEM_COUNT;
            let by_pathway = (*caps).chemosynthesis;
            for (n, &capacity) in by_pathway.iter().enumerate() {
                if capacity <= 0 {
                    continue;
                }
                let Some(p) = m.pathways.get(n) else {
                    continue;
                };
                if p.waste == reducer || p.substrate == reducer {
                    // A granule cannot be its own supply.
                    continue;
                }
                let latent_per_unit = self.latent_of(chem, p.substrate);
                let waste_available = (&*cyto)[p.waste];
                let reducer_available = (&*cyto)[reducer];
                let pairs = capacity
                    .min(waste_available / 2)
                    .min(reducer_available)
                    .max(0);
                if pairs <= 0 {
                    continue;
                }
                let gained_latent = (pairs as i64 * latent_per_unit as i64) / Q10_ONE as i64;
                let interior = &mut *cyto;
                interior[p.waste] = interior[p.waste].saturating_sub(pairs * 2);
                interior[p.substrate] = interior[p.substrate].saturating_add(pairs);
                interior[p.oxidant] = interior[p.oxidant].saturating_add(pairs);
                // The reducer oxidises to waste, one for one. Both halves through the ledger:
                // an unaccounted transmutation is indistinguishable from a conservation bug (I4).
                interior[reducer] = interior[reducer].saturating_sub(pairs);
                interior[p.waste] = interior[p.waste].saturating_add(pairs);
                ledger.convert(p.waste, p.substrate, pairs as i64);
                ledger.convert(p.waste, p.oxidant, pairs as i64);
                ledger.convert(reducer, p.waste, pairs as i64);
                report.fixed += gained_latent;
            }
        }

        // --- respiration: substrate + oxidant -> waste + energy ---
        let by_pathway = (*caps).respiration;
        for (n, &capacity) in by_pathway.iter().enumerate() {
            if capacity <= 0 {
                continue;
            }
            let Some(p) = m.pathways.get(n) else {
                continue;
            };
            let latent_per_unit = self.latent_of(chem, p.substrate);
            let (sub, ox) = {
                let interior = &*cyto;
                (interior[p.substrate], interior[p.oxidant])
            };
            let burn = capacity.min(sub).min(ox).max(0);
            if burn <= 0 {
                continue;
            }
            let released = (burn as i64 * latent_per_unit as i64) / Q10_ONE as i64;
            let recovered =
                (released * self.rates.respiration_efficiency as i64) / Q10_ONE as i64;
            // Two units come out for the two that went in, but not all of it is inert: a
            // share is reactive, and that share is what ages the cell.
            let exhaust = burn.saturating_mul(2);
            let reactive = q10_scale(exhaust, self.rates.reactive_fraction).min(exhaust);
            let inert = exhaust.saturating_sub(reactive);

            let interior = &mut *cyto;
            interior[p.substrate] = interior[p.substrate].saturating_sub(burn);
            interior[p.oxidant] = interior[p.oxidant].saturating_sub(burn);
            interior[p.waste] = interior[p.waste].saturating_add(inert);
            interior[p.reactive] = interior[p.reactive].saturating_add(reactive);

            // Reported as two balanced reactions, so the per-species claim stays exact and
            // an unaccounted transmutation still shows up as drift.
            let from_substrate = burn.min(inert);
            ledger.convert(p.substrate, p.waste, from_substrate as i64);
            ledger.convert(
                p.substrate,
                p.reactive,
                burn.saturating_sub(from_substrate) as i64,
            );
            let oxidant_inert = inert.saturating_sub(from_substrate);
            ledger.convert(p.oxidant, p.waste, oxidant_inert as i64);
            ledger.convert(
                p.oxidant,
                p.reactive,
                burn.saturating_sub(oxidant_inert) as i64,
            );
            report.reactive += reactive as i64;

            (*energy) = (*energy).saturating_add(crate::fixed::sat_i32(recovered));
            // The latent energy left the substrate; part became cell energy and the rest
            // became heat. Stored is unchanged by the first and reduced by the second,
            // which is exactly what dissipating the difference says.
            fate.dissipate = fate.dissipate.saturating_add((released - recovered).max(0));
            report.burned += burn as i64;
        }

        // --- growth: cytoplasm becoming body ---
        //
        // A cell puts structural matter into itself up to what its membrane can hold, and
        // its membrane's size is what says how big it means to be. This is the other half
        // of division: a daughter is born at half its parent's mass and has to earn the
        // rest back before it can divide in turn, which is what makes structural matter
        // the thing a population is ultimately limited by.
        //
        // Not a species change — the same chemical, moved from the cytoplasm to the body —
        // so it needs no ledger entry, only for both compartments to be counted.
        {
            let membrane = slots[0];
            let target =
                q10(membrane.param as i32).saturating_add((membrane.control[1] as i32).max(0));
            let room = target.saturating_sub(*mass);
            // And somewhere to put it. A cell wedged among neighbours cannot get bigger
            // any more than it can bud, and for the same reason.
            //
            // Growth was gated on nothing at all, which is how a slide with a bounded
            // *population* still ended up with 125% of its area covered in cells: division
            // stopped, and then every cell went on enlarging towards a target set by its
            // membrane parameter whether or not there was room. Overlap at that density is
            // not something a solver can fix — no arrangement of those cells has them clear
            // of each other, so the core floor cannot be honoured at any price.
            //
            // The matter simply stays in the cytoplasm, which is where it came from. That is
            // conserving, and it is not free storage either: the interior has a capacity
            // (see `biology::interior_capacity`), so a cell that cannot spend what it has
            // stops being able to take any more in.
            let wedged = self.rates.growth_pressure > 0
                && pressure > self.rates.growth_pressure;
            if room > 0 && !wedged {
                let sc = m.structural % CHEM_COUNT;
                let available = (&*cyto)[sc];
                let grown = self.rates.growth_rate.min(room).min(available);
                if grown > 0 {
                    (&mut *cyto)[sc] = (&*cyto)[sc].saturating_sub(grown);
                    (*mass) = (*mass).saturating_add(grown);
                    report.grown += grown as i64;
                }
            } else if wedged && self.rates.catabolism_rate > 0 && *mass > target {
                // The way out, and it stops at the wall. See `MetabolicRates::catabolism_rate`.
                //
                // **The floor is not optional and the first version did not have one.** A wedged
                // cell that may shrink without limit does not stop when it is small enough to
                // divide, because `pressure` is a statement about its *neighbours* and they are
                // still there: it keeps going. Measured on a quiet soup with no predator on it,
                // an unfloored rate of `q10(1)/4` took the median cell from mass 59 to **16**,
                // and `q10(1)` took it to 4 — the slide converting itself into twice as many
                // cells a quarter of the size, which is the same failure thinning the carbon
                // produces and just as unwanted.
                //
                // `target` is the mass the membrane is built to hold, which is the cell's own
                // statement of how big it means to be. Above it a cell is carrying body its wall
                // was not built for and may give it back; at it, it stops. So a wedged giant
                // still escapes — that is the whole point — and an ordinary cell sitting at its
                // own design size is not touched at all.
                let sc = m.structural % CHEM_COUNT;
                let headroom = crate::biology::interior_capacity_of(slots)
                    .saturating_sub((&*cyto)[sc])
                    .max(0);
                let spare = (*mass).saturating_sub(target).max(0);
                let shed = self.rates.catabolism_rate.min(headroom).min(spare).max(0);
                if shed > 0 {
                    (*mass) = (*mass).saturating_sub(shed);
                    (&mut *cyto)[sc] = (&*cyto)[sc].saturating_add(shed);
                    report.catabolised += shed as i64;
                }
            }
        }

        // --- catalase: a lysosome decomposes the cell's own reactive byproduct ---
        //
        // Peroxide decomposes in the water on its own, and inside a cell only if something
        // breaks it down. Real hydrogen peroxide needs catalase to go at any speed, and this
        // note used to say catalase *is* a lysosome and then not do anything about it — the
        // mechanism was named here and never built, so the only way out of a cytoplasm was to
        // excrete it.
        //
        // What that cost is `docs/ECONOMY.md` §12.1. Respiration's reactive share is a fixed
        // fraction of throughput, so a cell carrying four mitochondria makes four times the
        // peroxide, while excretion is one `EMIT` per pass of its genome — and adding organelles
        // lengthens the genome, so the cell excretes *less* often exactly as it needs to more.
        // Measured, a depth-four metabolic specialist reached 14.6 units against a tolerance
        // threshold of 8 with the water around it nearly empty, and died of it inside four
        // hundred ticks. The one specialisation the engine rewards was capped by its own exhaust.
        //
        // So it is built, on the organelle the note always named. Which makes stacking a
        // *coupled* investment rather than a free one: more mitochondria demand more catalase,
        // both cost slots and upkeep, and a cell that takes the engine without the enzyme dies
        // exactly as it did before.
        //
        // **Senescence is untouched.** `background_damage` is what ages every cell whatever it
        // is doing and no lysosome touches it; what a catalase removes is the *extra* ageing a
        // cell brings on itself by respiring hard. A scavenger that has paid for a lysosome no
        // longer also pays for breathing, which is the whole of what an antioxidant is for.
        //
        // Kept out of the water deliberately, as before: with interior *decay* — free, needing no
        // organelle — retaining peroxide was an advantage, because it decayed into carbon dioxide
        // right where photosynthesis needed it, and the strain that dutifully excreted its waste
        // lost every time for having given away its own food supply. Charging a slot and an
        // upkeep for the same service is what keeps that from coming back.
        {
            let by_pathway = (*caps).catalase;
            for (n, &capacity) in by_pathway.iter().enumerate() {
                if capacity <= 0 {
                    continue;
                }
                let Some(p) = m.pathways.get(n) else {
                    continue;
                };
                let held = (&*cyto)[p.reactive];
                let broken = capacity.min(held).max(0);
                if broken <= 0 {
                    continue;
                }
                let interior = &mut *cyto;
                interior[p.reactive] = interior[p.reactive].saturating_sub(broken);
                interior[p.waste] = interior[p.waste].saturating_add(broken);
                // A species change, so it goes through the ledger like every other one — an
                // unaccounted transmutation is indistinguishable from a conservation bug (I4).
                ledger.convert(p.reactive, p.waste, broken as i64);
                report.decayed += broken as i64;
            }
        }

        // --- toxicity: membrane damage from what the cell is carrying (SPEC §7.1) ---
        //
        // A toxin does harm only above a threshold, so carrying a little is survivable
        // and carrying a lot is not. That is what makes excreting it a strategy rather
        // than a formality, and what gives a `PUMP` something to be for.
        {
            let mut inflicted = 0i32;
            let interior = &*cyto;
            for &(c, toxicity) in toxic {
                let held: i32 = interior.get(c).copied().unwrap_or(0);
                let excess = held.saturating_sub(self.rates.toxicity_threshold);
                if excess > 0 {
                    inflicted = inflicted.saturating_add(q10_scale(excess, toxicity));
                }
            }
            // Wear, on top of whatever the cell is poisoning itself with. Everything ages
            // now, including the cells that never respire.
            inflicted = inflicted.saturating_add(self.rates.background_damage.max(0));
            inflicted = inflicted.saturating_add(senescent_wear(&self.rates, *age));

            // Repair, as far as the cell can pay for it. Bounded by three things: the
            // damage there is to mend, the rate it can mend at, and what it can afford.
            let want = self.rates.repair_per_tick.min(*damage).max(0);
            let repaired = if self.rates.repair_energy_per_unit > 0 && want > 0 {
                let affordable = (((*energy) as i64 * Q10_ONE as i64)
                    / self.rates.repair_energy_per_unit as i64)
                    .min(want as i64) as i32;
                let spent = q10_scale(affordable, self.rates.repair_energy_per_unit);
                (*energy) = (*energy).saturating_sub(spent);
                fate.dissipate = fate.dissipate.saturating_add((spent as i64).max(0));
                affordable
            } else {
                want
            };
            (*damage) = (*damage)
                .saturating_sub(repaired)
                .saturating_add(inflicted)
                .max(0);
            report.damage += inflicted as i64;

            // A membrane fails when the damage exceeds what was invested in it. That is
            // why membrane investment is a real trade-off and not just a number: it is
            // the cell's tolerance for its own chemistry.
            let tolerance = q10(slots[0].param as i32).max(q10(1));
            // Old age, which no repair bill buys off. See `MetabolicRates::lifespan`.
            if (*damage) > tolerance || (self.rates.lifespan > 0 && *age >= self.rates.lifespan) {
                fate.poisoned = true;
                report.poisoned = report.poisoned.saturating_add(1);
            }
        }

        // --- upkeep: the cost of being alive ---
        //
        // The floor first, then what the body costs, then what the cytoplasm costs. A cell
        // that has shed everything still pays to be a cell.
        //
        // Turgor goes in here rather than beside it deliberately: a cell that cannot meet
        // its bill is dying, and there is no reason a bill it ran up by hoarding should be
        // the one bill that cannot kill. It does not kill *suddenly*, which is the property
        // that matters — the charge rises smoothly with the load, so a lineage that is
        // over the line burns down a buffer measured in thousands of ticks and has all of
        // that time to excrete, build a vacuole, or divide the load in half. What it cannot
        // do is hold the matter and pay nothing.
        let upkeep = self
            .rates
            .metabolic_floor
            .max(0)
            .saturating_add((*caps).upkeep)
            .saturating_add(turgor_cost(
                &self.rates,
                crate::biology::osmotic_load_against(
                    &*cyto,
                    (*caps).sequestered,
                ),
            ))
            .saturating_add(leak_cost_against(&self.rates, *energy, (*caps).reserve));
        if upkeep > 0 {
            let paid = (*energy).min(upkeep);
            (*energy) = (*energy).saturating_sub(paid);
            fate.dissipate = fate.dissipate.saturating_add((paid as i64).max(0));
            // What it actually paid, not what it owed — so a cell that cannot meet its
            // upkeep dims, which is what starving looks like from the outside.
            emit_into(emission, crate::organelle::OrganelleType::EM_METABOLIC, paid);
            if paid < upkeep {
                // It could not pay. A cell that cannot meet its own upkeep is dying, and
                // the bookkeeping phase is where that is acted on.
                fate.starved = true;
                report.starved = report.starved.saturating_add(1);
            }
        }

        (*age) = (*age).saturating_add(1);
        fate
    }

    /// How much matter one cell's organelles of a given type can convert this tick.
    ///
    /// Only finished organelles count: a half-built chloroplast is matter the cell is
    /// carrying, not machinery it can use (SPEC §6.2).
    /// Conversion capacity per pathway, for one organelle type, in one pass.
    ///
    /// One walk of the sixteen slots rather than one per pathway. The old shape scanned the
    /// slots once per organelle type; this scans them once per type and bins by pathway, so
    /// four reactions cost *less* slot-walking than the single one did, not four times more.
    fn capacity_by_pathway(
        &self,
        cells: &CellArena,
        i: usize,
        kind: OrganelleType,
    ) -> [i32; PATHWAY_COUNT] {
        let mut total = [0i32; PATHWAY_COUNT];
        for o in cells.slots(i) {
            if o.kind != kind || !o.is_active() {
                continue;
            }
            let rate = if kind == OrganelleType::Chloroplast {
                self.rates.photosynthesis_per_param
            } else {
                self.rates.throughput_per_param
            };
            let size = rate.saturating_mul(o.param as i32);
            let n = MetabolicChemistry::pathway_index(o.control[1]);
            if let Some(slot) = total.get_mut(n) {
                *slot = slot.saturating_add(q10_scale(size, o.throttle()));
            }
        }
        total
    }
}

/// Recompute the world's stored energy from what is actually there.
///
/// The independent check that makes I5 mean something: the ledger claims a figure, and this
/// derives one from the cells and the fluid. Two different calculations agreeing is evidence;
/// a ledger agreeing with itself is not.
#[must_use]
pub fn recompute_stored(
    cells: &CellArena,
    substrate: &Substrate,
    chem: &ChemTable,
    metabolism: &Metabolism,
) -> i64 {
    let m = metabolism.catalogue.metabolism;
    let in_cells = cells.total_interior();
    let in_fluid = substrate.total_chem();

    // Every *distinct* substrate, each at its own yield. Distinct because two pathways may
    // share one — the default set runs three of the four on oxygen as oxidant and two of them
    // on sugar — and counting a shared substrate twice would inflate the world's stored energy
    // by exactly the amount that makes I5 fail.
    let latent: i64 = m
        .substrates()
        .into_iter()
        .map(|c| {
            let c = c % CHEM_COUNT;
            let quantity = in_cells[c] + in_fluid[c];
            (quantity * metabolism.latent_of(chem, c) as i64) / Q10_ONE as i64
        })
        .sum();

    cells.total_energy() + latent
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::{CellId, CellSeed};
    use crate::fixed::q10;
    use crate::genome::GenomePool;
    use crate::organelle::Organelle;

    fn world() -> (
        CellArena,
        Substrate,
        ChemTable,
        Ledger,
        Metabolism,
        GenomePool,
    ) {
        (
            CellArena::new(),
            Substrate::new(8, 8).unwrap(),
            ChemTable::spec_default(),
            Ledger::new(),
            Metabolism::default(),
            GenomePool::new(),
        )
    }

    fn spawn(cells: &mut CellArena, pool: &GenomePool) -> usize {
        let id = cells.spawn(CellSeed {
            x: crate::fixed::pos(4),
            y: crate::fixed::pos(4),
            mass: q10(10),
            energy: q10(100),
            membrane: 16,
            key: 0,
            badge: 0,
            species: 0,
            parent: CellId::NONE,
            birth_tick: 0,
            genome: pool.intern(vec![0x2E]).unwrap(),
        });
        cells.index(id).unwrap()
    }

    /// Per-species totals across cells and fluid — what the ledger claims to know.
    fn total_matter(cells: &CellArena, substrate: &Substrate) -> [i64; CHEM_COUNT] {
        let a = cells.total_interior();
        let b = substrate.total_chem();
        std::array::from_fn(|c| a[c] + b[c])
    }

    /// Total matter across every species — the quantity no reaction may move.
    fn grand_total(cells: &CellArena, substrate: &Substrate) -> i64 {
        total_matter(cells, substrate).iter().sum()
    }

    #[test]
    fn an_idle_cell_wears_out_even_though_nothing_poisons_it() {
        // The gap this closes: peroxide is respiration's byproduct, so a cell with no
        // mitochondrion made no poison, took no damage and lived forever. Between 44% and 80%
        // of a soup was exactly that — inert hulls with about one organelle and ages in the
        // tens of thousands.
        //
        // Deliberately not an age limit. Nothing counts birthdays. Damage accrues and repair
        // costs energy, so a cell lives as long as it can afford to keep mending itself.
        let (mut cells, sub, chem, mut ledger, met, pool) = world();
        assert!(met.rates.background_damage > 0, "nothing wears out");

        let i = spawn(&mut cells, &pool);
        cells.energy[i] = 0;
        let mut starving = Vec::new();
        met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());
        assert_eq!(
            cells.damage[i], met.rates.background_damage,
            "a cell carrying no toxin at all took no wear"
        );

        // With nothing to pay with, damage only goes up, and the membrane eventually fails on
        // its own tolerance rather than on a clock.
        let tolerance = q10(cells.slots(i)[0].param as i32).max(q10(1));
        let mut ticks = 0u32;
        while cells.damage[i] <= tolerance && ticks < 100_000 {
            cells.energy[i] = 0;
            met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());
            ticks += 1;
        }
        assert!(
            cells.damage[i] > tolerance,
            "an unmaintained cell never failed in 100,000 ticks"
        );
        // Thousands of ticks, not hundreds: a nudge into oblivion, as asked for.
        assert!(
            ticks > 1_000,
            "an unmaintained cell died in {ticks} ticks; that is a cull, not wear"
        );
    }

    #[test]
    fn repair_costs_energy_and_a_cell_that_can_pay_stays_whole() {
        let (mut cells, sub, chem, mut ledger, met, pool) = world();
        let i = spawn(&mut cells, &pool);
        cells.damage[i] = q10(5);
        cells.energy[i] = q10(10_000);
        let before = cells.energy[i];

        let mut starving = Vec::new();
        met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());

        assert!(
            cells.damage[i] < q10(5),
            "a cell that could pay did not mend"
        );
        assert!(
            cells.energy[i] < before,
            "mending cost nothing, so maintenance is not part of the budget"
        );
    }

    #[test]
    fn a_cell_with_no_energy_cannot_mend_at_all() {
        // The other half of charging for it: repair is not something a dying cell gets for
        // free. This is what makes falling behind irreversible rather than a plateau.
        let (mut cells, sub, chem, mut ledger, met, pool) = world();
        let i = spawn(&mut cells, &pool);
        cells.damage[i] = q10(5);
        cells.energy[i] = 0;

        let mut starving = Vec::new();
        met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());
        assert!(
            cells.damage[i] >= q10(5),
            "a cell with no energy repaired itself anyway"
        );
    }

    #[test]
    fn an_idle_cell_pays_a_floor_and_eventually_runs_out() {
        // The floor exists because organelle upkeep scales with what a cell carries, so a cell
        // that has shed everything sheds its costs and lives forever doing nothing. It is
        // meant to be a nudge, not a cull: a bare hull should take a long time to go, and a
        // working cell should not notice it.
        let rates = MetabolicRates::reference();
        assert!(rates.metabolic_floor > 0, "there is no floor at all");

        let catalogue = OrganelleCatalogue::reference();
        let mut bare = [Organelle::empty(); crate::organelle::SLOT_COUNT];
        bare[0] = Organelle::finished(OrganelleType::Membrane, 24);
        let hull_upkeep = catalogue.upkeep(&bare);
        let hull_total = hull_upkeep + rates.metabolic_floor;

        // A working body: membrane, nucleus, mitochondrion, chloroplast.
        let mut working = bare;
        working[1] = Organelle::finished(OrganelleType::Nucleus, 40);
        working[2] = Organelle::finished(OrganelleType::Mitochondrion, 50);
        working[3] = Organelle::finished(OrganelleType::Chloroplast, 60);
        let working_total = catalogue.upkeep(&working) + rates.metabolic_floor;

        // The floor has to be a real share of an idle cell's costs, or it changes nothing...
        assert!(
            rates.metabolic_floor * 4 > hull_total,
            "the floor is lost in the noise of a bare membrane's own upkeep"
        );
        // ...and a small share of a working one's, or it is a cull rather than a nudge.
        assert!(
            rates.metabolic_floor * 3 < working_total,
            "the floor is a large share of a working cell's upkeep; that is a cull"
        );
        // Which together means an idle hull is a long time dying. Thousands of ticks from a
        // typical energy reserve, not hundreds.
        let reserve = q10(400);
        assert!(
            reserve / hull_total > 1_000,
            "a hull with a full reserve dies in {} ticks; too abrupt",
            reserve / hull_total
        );
    }

    #[test]
    fn respiration_conserves_matter_and_yields_energy() {
        let (mut cells, sub, chem, mut ledger, met, pool) = world();
        let i = spawn(&mut cells, &pool);
        cells.slots_mut(i)[2] = Organelle::finished(OrganelleType::Mitochondrion, 200);
        let m = met.catalogue.metabolism;
        cells.interior_mut(i)[m.primary().substrate] = q10(50);
        cells.interior_mut(i)[m.primary().oxidant] = q10(50);

        ledger.set_baseline(total_matter(&cells, &sub));
        let before_total = grand_total(&cells, &sub);
        let before_energy = cells.energy[i];
        let mut starving = Vec::new();
        let report = met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());

        assert!(report.burned > 0, "nothing was respired");
        assert!(
            cells.energy[i] > before_energy,
            "respiration yielded no energy"
        );
        assert_eq!(
            grand_total(&cells, &sub),
            before_total,
            "respiration created or destroyed matter"
        );
        // A reaction moves matter between species, so the per-species claim only holds if
        // the reaction reported itself.
        ledger
            .check_matter(&total_matter(&cells, &sub))
            .expect("respiration did not account for what it transmuted");
        assert!(ledger.converted() > 0);
    }

    #[test]
    fn photosynthesis_conserves_matter_and_costs_light() {
        let (mut cells, mut sub, chem, mut ledger, met, pool) = world();
        for y in 0..8 {
            for x in 0..8 {
                let idx = sub.index(x, y);
                sub.light_mut()[idx] = Q10_ONE;
            }
        }
        let i = spawn(&mut cells, &pool);
        cells.slots_mut(i)[3] = Organelle::finished(OrganelleType::Chloroplast, 200);
        let m = met.catalogue.metabolism;
        cells.interior_mut(i)[m.primary().waste] = q10(100);

        ledger.set_baseline(total_matter(&cells, &sub));
        let before = grand_total(&cells, &sub);
        let mut starving = Vec::new();
        let report = met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());

        assert!(report.fixed > 0, "nothing was photosynthesised");
        assert!(report.absorbed > 0, "light was free");
        assert!(cells.interior(i)[m.primary().substrate] > 0);
        assert_eq!(
            grand_total(&cells, &sub),
            before,
            "photosynthesis created or destroyed matter"
        );
        ledger
            .check_matter(&total_matter(&cells, &sub))
            .expect("photosynthesis did not account for what it transmuted");
    }

    #[test]
    fn a_mitochondrion_burns_only_the_substrate_it_is_set_to() {
        // The whole point of M10.3. Before it, a mitochondrion burned *the* substrate and
        // `lipid` was a food with an energy yield that nothing in the engine could eat.
        let (mut cells, sub, chem, mut ledger, met, pool) = world();
        let m = met.catalogue.metabolism;
        let one = m.pathway(1);
        assert_ne!(
            one.substrate,
            m.primary().substrate,
            "the default set offers no alternative to test against"
        );

        let i = spawn(&mut cells, &pool);
        let mut mito = Organelle::finished(OrganelleType::Mitochondrion, 200);
        mito.control[1] = 1;
        cells.slots_mut(i)[2] = mito;

        // Fed the *primary* pathway's substrate, which this mitochondrion cannot touch.
        cells.interior_mut(i)[m.primary().substrate] = q10(50);
        cells.interior_mut(i)[m.primary().oxidant] = q10(50);
        let mut starving = Vec::new();
        let report = met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());
        assert_eq!(report.burned, 0, "it burned a substrate it was not set to");
        assert_eq!(cells.interior(i)[m.primary().substrate], q10(50));

        // Fed its own, it eats.
        cells.interior_mut(i)[one.substrate] = q10(50);
        let report = met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());
        assert!(report.burned > 0, "it would not burn its own substrate");
    }

    #[test]
    fn a_richer_substrate_yields_more_energy() {
        // Lipid is worth 1536 against sugar's 1024 in the default table, and has been since
        // M2 — with nothing able to collect the difference. Now the choice is worth making.
        let m = MetabolicChemistry::default();
        let chem = ChemTable::spec_default();
        let (rich, plain) = (m.pathway(1).substrate, m.primary().substrate);
        assert!(
            chem.get(rich).energy_yield > chem.get(plain).energy_yield,
            "the alternative pathway is not actually richer, so this proves nothing"
        );

        let gain = |pathway: i16| {
            let (mut cells, sub, chem, mut ledger, met, pool) = world();
            let i = spawn(&mut cells, &pool);
            let mut mito = Organelle::finished(OrganelleType::Mitochondrion, 200);
            mito.control[1] = pathway;
            cells.slots_mut(i)[2] = mito;
            let p = *met.catalogue.metabolism.pathway(pathway);
            cells.interior_mut(i)[p.substrate] = q10(50);
            cells.interior_mut(i)[p.oxidant] = q10(50);
            let before = cells.energy[i];
            let mut starving = Vec::new();
            met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());
            cells.energy[i] - before
        };
        assert!(
            gain(1) > gain(0),
            "burning the richer substrate paid no better"
        );
    }

    #[test]
    fn two_pathways_in_one_cell_both_run_and_still_conserve_matter() {
        // A generalist: one chloroplast making sugar, one mitochondrion burning lipid. It
        // should photosynthesise and starve at the same time, which is exactly the trap that
        // makes pathway choice a real decision — and whatever it does, matter must balance.
        let (mut cells, mut sub, chem, mut ledger, met, pool) = world();
        for y in 0..8 {
            for x in 0..8 {
                let idx = sub.index(x, y);
                sub.light_mut()[idx] = Q10_ONE;
            }
        }
        let i = spawn(&mut cells, &pool);
        let m = met.catalogue.metabolism;

        let mut chloro = Organelle::finished(OrganelleType::Chloroplast, 200);
        chloro.control[1] = 0;
        cells.slots_mut(i)[3] = chloro;
        let mut mito = Organelle::finished(OrganelleType::Mitochondrion, 200);
        mito.control[1] = 1;
        cells.slots_mut(i)[2] = mito;

        cells.interior_mut(i)[m.primary().waste] = q10(100);
        cells.interior_mut(i)[m.pathway(1).substrate] = q10(30);
        cells.interior_mut(i)[m.pathway(1).oxidant] = q10(30);

        ledger.set_baseline(total_matter(&cells, &sub));
        let before = grand_total(&cells, &sub);
        let mut starving = Vec::new();
        let report = met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());

        assert!(report.fixed > 0, "the chloroplast did nothing");
        assert!(report.burned > 0, "the mitochondrion did nothing");
        assert_eq!(
            grand_total(&cells, &sub),
            before,
            "running two pathways created or destroyed matter"
        );
        ledger
            .check_matter(&total_matter(&cells, &sub))
            .expect("two pathways did not account for what they transmuted");
    }

    #[test]
    fn an_organelle_that_was_never_configured_runs_the_world_it_always_ran() {
        // Backwards compatibility, asserted rather than assumed. Every genome written before
        // M10.3 leaves `control[1]` at zero, and pathway zero is the reaction M2 through M9
        // ran on — so those genomes must behave exactly as they did.
        let (mut cells, sub, chem, mut ledger, met, pool) = world();
        let i = spawn(&mut cells, &pool);
        let mito = Organelle::finished(OrganelleType::Mitochondrion, 200);
        assert_eq!(mito.control[1], 0, "a fresh organelle is not on pathway 0");
        cells.slots_mut(i)[2] = mito;
        let m = met.catalogue.metabolism;
        cells.interior_mut(i)[m.primary().substrate] = q10(50);
        cells.interior_mut(i)[m.primary().oxidant] = q10(50);
        let mut starving = Vec::new();
        let report = met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());
        assert!(
            report.burned > 0,
            "an unconfigured mitochondrion did nothing"
        );
    }

    #[test]
    fn the_loop_closes_over_many_ticks() {
        // The property the whole design rests on: a cell with both organelles cycles matter
        // between substrate and waste indefinitely, and the totals never move.
        let (mut cells, mut sub, chem, mut ledger, met, pool) = world();
        for y in 0..8 {
            for x in 0..8 {
                let idx = sub.index(x, y);
                sub.light_mut()[idx] = Q10_ONE;
            }
        }
        let i = spawn(&mut cells, &pool);
        cells.slots_mut(i)[2] = Organelle::finished(OrganelleType::Mitochondrion, 120);
        cells.slots_mut(i)[3] = Organelle::finished(OrganelleType::Chloroplast, 120);
        let m = met.catalogue.metabolism;
        cells.interior_mut(i)[m.primary().substrate] = q10(200);
        cells.interior_mut(i)[m.primary().oxidant] = q10(200);
        cells.interior_mut(i)[m.primary().waste] = q10(200);
        cells.energy[i] = q10(10_000);

        ledger.set_baseline(total_matter(&cells, &sub));
        let before = grand_total(&cells, &sub);
        let mut starving = Vec::new();
        for tick in 0..2_000 {
            met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());
            assert_eq!(
                grand_total(&cells, &sub),
                before,
                "total matter moved at tick {tick}"
            );
            ledger
                .check_matter(&total_matter(&cells, &sub))
                .unwrap_or_else(|e| panic!("unaccounted transmutation at tick {tick}: {e}"));
        }
        assert!(ledger.energy_in() > 0, "no light was ever absorbed");
        assert!(ledger.energy_out() > 0, "no heat was ever exported");
    }

    #[test]
    fn energy_accounting_holds_against_an_independent_recomputation() {
        // I5 checked the way it has to be checked: the ledger's claim against a figure
        // derived from the world rather than from the ledger.
        let (mut cells, mut sub, chem, mut ledger, met, pool) = world();
        for y in 0..8 {
            for x in 0..8 {
                let idx = sub.index(x, y);
                sub.light_mut()[idx] = Q10_ONE;
            }
        }
        let i = spawn(&mut cells, &pool);
        cells.slots_mut(i)[2] = Organelle::finished(OrganelleType::Mitochondrion, 90);
        cells.slots_mut(i)[3] = Organelle::finished(OrganelleType::Chloroplast, 90);
        let m = met.catalogue.metabolism;
        cells.interior_mut(i)[m.primary().substrate] = q10(100);
        cells.interior_mut(i)[m.primary().oxidant] = q10(100);
        cells.interior_mut(i)[m.primary().waste] = q10(100);

        // Adopt the world's starting energy as the baseline, the way World::new does for
        // matter: what was there at the start was not "absorbed".
        let baseline = recompute_stored(&cells, &sub, &chem, &met);
        ledger.set_energy_baseline(baseline);

        let mut starving = Vec::new();
        for tick in 0..1_000 {
            met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());
            ledger
                .check_energy()
                .unwrap_or_else(|e| panic!("identity broke at tick {tick}: {e}"));
            let actual = recompute_stored(&cells, &sub, &chem, &met);
            assert_eq!(
                ledger.energy_stored(),
                actual,
                "at tick {tick}: the ledger claims {} but the world holds {actual}",
                ledger.energy_stored()
            );
        }
    }

    #[test]
    fn a_toxin_damages_a_membrane_only_above_its_threshold() {
        // SPEC §7.1: "membrane damage per unit above threshold". Below it a cell is coping,
        // which is what makes excreting a toxin a strategy rather than a formality.
        //
        // Background wear switched off, so this measures the toxin and only the toxin.
        // Everything ages now — see `an_idle_cell_wears_out_even_though_nothing_poisons_it` —
        // and leaving it on here would make "a survivable dose did no harm" a claim about the
        // sum of two mechanisms rather than about toxicity.
        let (mut cells, sub, chem, mut ledger, mut met, pool) = world();
        met.rates.background_damage = 0;
        let toxin = chem
            .all()
            .iter()
            .position(|d| d.toxicity > 0)
            .expect("the default table has a toxin");

        let tolerable = spawn(&mut cells, &pool);
        cells.interior_mut(tolerable)[toxin] = met.rates.toxicity_threshold / 2;
        let poisoned = spawn(&mut cells, &pool);
        cells.interior_mut(poisoned)[toxin] = met.rates.toxicity_threshold * 20;

        ledger.absorb(q10(100_000) as i64);
        let mut starving = Vec::new();
        let report = met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());

        assert_eq!(cells.damage[tolerable], 0, "a survivable dose did harm");
        assert!(cells.damage[poisoned] > 0, "an overdose did none");
        assert!(report.damage > 0);
    }

    #[test]
    fn a_membrane_fails_when_damage_exceeds_what_was_invested_in_it() {
        // Membrane investment is the cell's tolerance for its own chemistry, which is what
        // makes it a real trade-off rather than a number.
        let (mut cells, sub, chem, mut ledger, met, pool) = world();
        let toxin = chem.all().iter().position(|d| d.toxicity > 0).unwrap();
        let i = spawn(&mut cells, &pool);
        cells.interior_mut(i)[toxin] = met.rates.toxicity_threshold * 200;
        ledger.absorb(q10(100_000) as i64);

        let mut starving = Vec::new();
        let mut ticks = 0;
        while starving.is_empty() && ticks < 10_000 {
            met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());
            ticks += 1;
        }
        assert!(!starving.is_empty(), "a poisoned cell never died");
        assert_eq!(starving[0], cells.id_at(i));
    }

    #[test]
    fn damage_heals_when_the_toxin_is_gone() {
        // Otherwise the first whiff of a toxin would eventually be a death sentence, and
        // there would be no point in a cell ever clearing itself out.
        let (mut cells, sub, chem, mut ledger, met, pool) = world();
        let i = spawn(&mut cells, &pool);
        cells.damage[i] = q10(10);
        ledger.absorb(q10(100_000) as i64);
        let before = cells.damage[i];
        let mut starving = Vec::new();
        for _ in 0..200 {
            met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());
        }
        assert!(cells.damage[i] < before, "damage never healed");
    }

    #[test]
    fn a_world_with_no_toxin_takes_no_damage() {
        let (mut cells, sub, mut chem, mut ledger, mut met, pool) = world();
        let defs: Vec<_> = chem
            .all()
            .iter()
            .map(|d| crate::chem::ChemicalDef {
                toxicity: 0,
                ..d.clone()
            })
            .collect();
        chem = ChemTable::new(defs);
        // As above: this is a claim about toxins, so wear is switched off for it.
        met.rates.background_damage = 0;
        let i = spawn(&mut cells, &pool);
        for c in 0..CHEM_COUNT {
            cells.interior_mut(i)[c] = q10(10_000);
        }
        ledger.absorb(q10(100_000) as i64);
        let mut starving = Vec::new();
        let report = met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());
        assert_eq!(report.damage, 0);
        assert_eq!(cells.damage[i], 0);
    }

    /// The cheapest way to hold a cell's whole solute load in one place, for the turgor tests.
    fn load_with(cells: &mut CellArena, i: usize, capacities: i32) {
        for c in 0..CHEM_COUNT {
            cells.interior_mut(i)[c] = 0;
        }
        cells.interior_mut(i)[0] =
            crate::biology::BASE_INTERIOR_CAPACITY.saturating_mul(capacities);
    }

    /// What a cell pays this tick, isolated by giving it enough to pay with and reading back.
    fn billed(met: &Metabolism, cells: &mut CellArena, sub: &Substrate, chem: &ChemTable) -> i32 {
        let i = 0;
        cells.energy[i] = i32::MAX / 2;
        let before = cells.energy[i];
        let mut ledger = Ledger::new();
        ledger.absorb(i64::from(i32::MAX));
        let mut starving = Vec::new();
        met.step(cells, sub, chem, &mut ledger, &mut starving, &[], &mut Vec::new());
        assert!(
            starving.is_empty(),
            "the fixture is meant to be able to afford itself"
        );
        before - cells.energy[i]
    }

    #[test]
    fn turgor_costs_nothing_below_the_threshold() {
        let (mut cells, sub, chem, _, mut met, pool) = world();
        // Nothing else may move the interior while this is being read.
        met.rates.throughput_per_param = 0;
        met.rates.photosynthesis_per_param = 0;
        met.rates.growth_rate = 0;
        met.rates.background_damage = 0;
        let i = spawn(&mut cells, &pool);
        assert_eq!(i, 0);

        load_with(&mut cells, i, 3);
        let lean = billed(&met, &mut cells, &sub, &chem);
        load_with(&mut cells, i, 4);
        let brimming = billed(&met, &mut cells, &sub, &chem);
        assert_eq!(
            lean, brimming,
            "a cell at the threshold is isotonic and pays exactly what a lean one pays"
        );
        assert_eq!(
            turgor_cost(&met.rates, crate::biology::osmotic_load(&cells, i)),
            0
        );
    }

    #[test]
    fn turgor_rises_with_the_square_of_what_is_held() {
        let rates = MetabolicRates::reference();
        let cap = i64::from(crate::biology::BASE_INTERIOR_CAPACITY);
        let over = |n: i64| turgor_cost(&rates, i64::from(rates.osmotic_threshold) + n * cap);

        assert_eq!(over(0), 0);
        let one = over(1);
        assert!(one > 0, "a whole capacity over the line is not free");
        // Quadratic, to integer truncation: four times at two over, nine at three.
        assert!(
            (over(2) - 4 * one).abs() <= 4,
            "{} against {}",
            over(2),
            4 * one
        );
        assert!(
            (over(3) - 9 * one).abs() <= 9,
            "{} against {}",
            over(3),
            9 * one
        );
        // And it is worth paying attention to at the load a converged pack was measured at.
        assert!(
            over(6) > rates.metabolic_floor * 30,
            "six capacities over should dwarf the floor, not tickle it"
        );
    }

    #[test]
    fn a_vacuole_takes_solute_out_of_solution() {
        let (mut cells, sub, chem, _, mut met, pool) = world();
        met.rates.throughput_per_param = 0;
        met.rates.photosynthesis_per_param = 0;
        met.rates.growth_rate = 0;
        met.rates.background_damage = 0;
        let i = spawn(&mut cells, &pool);
        load_with(&mut cells, i, 6);

        let exposed = crate::biology::osmotic_load(&cells, i);
        let without = billed(&met, &mut cells, &sub, &chem);

        // 64 units of vacuole is one whole `BASE_INTERIOR_CAPACITY` out of solution.
        cells.slots_mut(i)[2] = Organelle::finished(OrganelleType::Vacuole, 64);
        let sheltered = crate::biology::osmotic_load(&cells, i);
        assert_eq!(
            exposed - sheltered,
            i64::from(crate::biology::BASE_INTERIOR_CAPACITY),
            "the polymer is the same matter, and it is not pulling water in"
        );

        let with = billed(&met, &mut cells, &sub, &chem);
        let vacuole_upkeep = met.catalogue.spec(OrganelleType::Vacuole).upkeep_cost(64);
        assert!(
            with < without,
            "the vacuole has to pay for itself: {with} against {without} plus {vacuole_upkeep}"
        );
        assert_eq!(
            cells.interior(i).iter().map(|&v| i64::from(v)).sum::<i64>(),
            i64::from(crate::biology::BASE_INTERIOR_CAPACITY) * 6,
            "and it holds exactly as much matter either way"
        );
    }

    #[test]
    fn turgor_is_absent_when_the_rate_is_zero() {
        let mut rates = MetabolicRates::reference();
        rates.osmotic_upkeep = 0;
        assert_eq!(turgor_cost(&rates, i64::from(i32::MAX)), 0);
    }

    /// Nothing a genome can do to its own cytoplasm may overflow the charge.
    #[test]
    fn turgor_is_total() {
        let mut rates = MetabolicRates::reference();
        for upkeep in [0, 1, Q10_ONE / 32, Q10_ONE, i32::MAX] {
            for threshold in [
                i32::MIN,
                -1,
                0,
                1,
                4 * crate::biology::BASE_INTERIOR_CAPACITY,
                i32::MAX,
            ] {
                rates.osmotic_upkeep = upkeep;
                rates.osmotic_threshold = threshold;
                for load in [
                    i64::MIN,
                    -1,
                    0,
                    1,
                    i64::from(i32::MAX),
                    i64::from(i32::MAX) * 16,
                ] {
                    let charge = turgor_cost(&rates, load);
                    assert!(
                        charge >= 0,
                        "upkeep {upkeep} threshold {threshold} load {load}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_cell_below_the_reserve_leaks_nothing() {
        let rates = MetabolicRates::reference();
        assert_eq!(leak_cost(&rates, 0), 0);
        assert_eq!(leak_cost(&rates, rates.energy_reserve), 0);
        assert!(leak_cost(&rates, rates.energy_reserve + q10(1000)) > 0);
    }

    /// The property the whole mechanism rests on: a leak is not a ceiling.
    #[test]
    fn the_leak_can_never_take_more_than_the_surplus() {
        let mut rates = MetabolicRates::reference();
        for leak in [1, Q10_ONE / 64, Q10_ONE / 2, Q10_ONE, i32::MAX] {
            for reserve in [i32::MIN, 0, 1, q10(2000), i32::MAX] {
                rates.energy_leak = leak;
                rates.energy_reserve = reserve;
                for energy in [0, 1, q10(1), q10(2000), q10(100_000), i32::MAX] {
                    let charge = leak_cost(&rates, energy);
                    assert!(charge >= 0, "leak {leak} reserve {reserve} energy {energy}");
                    assert!(
                        charge <= energy,
                        "a leak that takes more than the cell holds is a cull: \
                         leak {leak} reserve {reserve} energy {energy} charge {charge}"
                    );
                    let surplus = energy.saturating_sub(reserve.max(0)).max(0);
                    assert!(
                        charge <= surplus,
                        "and it may not reach into the reserve: {charge} of {surplus}"
                    );
                }
            }
        }
    }

    /// The fixed point, demonstrated rather than asserted about: a cell with a fat bank and no
    /// income falls towards the reserve and stops there instead of emptying.
    #[test]
    fn a_hoard_relaxes_to_the_reserve_and_no_further() {
        let (mut cells, sub, chem, mut ledger, mut met, pool) = world();
        // No income, no conversions, no wear: the leak is the only thing moving.
        met.rates.throughput_per_param = 0;
        met.rates.photosynthesis_per_param = 0;
        met.rates.growth_rate = 0;
        met.rates.background_damage = 0;
        met.rates.metabolic_floor = 0;
        met.rates.osmotic_upkeep = 0;
        let i = spawn(&mut cells, &pool);
        cells.slots_mut(i)[0] = Organelle::finished(OrganelleType::Membrane, 0);
        cells.energy[i] = met.rates.energy_reserve.saturating_mul(8);
        ledger.absorb(i64::from(cells.energy[i]) * 2);

        let mut starving = Vec::new();
        for _ in 0..4000 {
            met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());
        }
        assert!(
            starving.is_empty(),
            "the leak starved a cell, which it must never do"
        );
        assert!(
            cells.energy[i] > 0,
            "it drained the cell to nothing instead of to the reserve"
        );
        assert!(
            cells.energy[i] <= met.rates.energy_reserve + q10(1),
            "it settled at {} against a reserve of {}",
            cells.energy[i],
            met.rates.energy_reserve
        );
    }

    #[test]
    fn the_leak_is_absent_when_the_rate_is_zero() {
        let mut rates = MetabolicRates::reference();
        rates.energy_leak = 0;
        assert_eq!(leak_cost(&rates, i32::MAX), 0);
    }

    #[test]
    fn upkeep_starves_a_cell_that_cannot_pay() {
        let (mut cells, sub, chem, mut ledger, met, pool) = world();
        let i = spawn(&mut cells, &pool);
        cells.slots_mut(i)[1] = Organelle::finished(OrganelleType::Nucleus, 255);
        cells.energy[i] = 1;

        let mut starving = Vec::new();
        ledger.absorb(1_000_000);
        let report = met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());
        assert_eq!(report.starved, 1);
        assert_eq!(starving, vec![cells.id_at(i)]);
        assert_eq!(cells.energy[i], 0, "it spent everything it had trying");
    }

    #[test]
    fn a_cell_with_no_machinery_still_ages_and_pays() {
        let (mut cells, sub, chem, mut ledger, met, pool) = world();
        let i = spawn(&mut cells, &pool);
        ledger.absorb(q10(1000) as i64);
        let mut starving = Vec::new();
        met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());
        assert_eq!(cells.age[i], 1);
        assert!(
            cells.energy[i] < q10(100),
            "the membrane's upkeep is the floor on the cost of being alive"
        );
    }

    #[test]
    fn an_unfinished_organelle_does_nothing_but_still_costs() {
        let (mut cells, sub, chem, mut ledger, met, pool) = world();
        let i = spawn(&mut cells, &pool);
        cells.slots_mut(i)[2] = Organelle {
            remaining_build: 5,
            ..Organelle::finished(OrganelleType::Mitochondrion, 200)
        };
        let m = met.catalogue.metabolism;
        cells.interior_mut(i)[m.primary().substrate] = q10(50);
        cells.interior_mut(i)[m.primary().oxidant] = q10(50);

        let mut starving = Vec::new();
        let report = met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());
        assert_eq!(report.burned, 0, "a half-built mitochondrion must be inert");
        assert!(cells.energy[i] < q10(100), "but it is still being carried");
    }

    #[test]
    fn the_throttle_controls_the_rate() {
        // The genome's only handle on its own metabolism. Without this a cell could not
        // choose to idle, and dormancy would not be an evolvable strategy.
        let (mut cells, sub, chem, mut ledger, met, pool) = world();
        let m = met.catalogue.metabolism;
        let mut burned = Vec::new();
        for throttle in [0, Q10_ONE / 4, Q10_ONE] {
            let i = spawn(&mut cells, &pool);
            let mut organelle = Organelle::finished(OrganelleType::Mitochondrion, 200);
            organelle.control[0] = throttle as i16;
            cells.slots_mut(i)[2] = organelle;
            cells.interior_mut(i)[m.primary().substrate] = q10(50);
            cells.interior_mut(i)[m.primary().oxidant] = q10(50);
            let mut starving = Vec::new();
            let report = met.step(&mut cells, &sub, &chem, &mut ledger, &mut starving, &[], &mut Vec::new());
            burned.push(report.burned);
            cells.despawn(cells.id_at(i));
        }
        assert_eq!(burned[0], 0, "a closed throttle should burn nothing");
        assert!(burned[1] > 0 && burned[1] < burned[2], "{burned:?}");
    }

    #[test]
    fn shading_at_zero_is_off_and_never_brightens() {
        // At an occlusion of zero a cell in a crowd is lit exactly as it was. Whether zero is the
        // *default* is the economy's business, not this test's.
        let off = MetabolicRates {
            light_occlusion: 0,
            ..MetabolicRates::reference()
        };
        for pressure in [0, Q10_ONE, Q10_ONE * 8, i32::MAX] {
            assert_eq!(shaded(Q10_ONE, pressure, &off), Q10_ONE);
        }

        let on = MetabolicRates {
            light_occlusion: Q10_ONE / 8,
            ..MetabolicRates::reference()
        };
        // A cell nothing is pressing on is unshaded, by construction rather than by calibration.
        assert_eq!(shaded(Q10_ONE, 0, &on), Q10_ONE);
        // And one that is being pressed gets less, monotonically, without ever going dark or
        // negative — for any input a crowd can produce.
        let mut last = shaded(Q10_ONE, 0, &on);
        for k in 1..64 {
            let now = shaded(Q10_ONE, Q10_ONE * k, &on);
            assert!(now <= last, "shading brightened at pressure {k}");
            assert!(now >= 0, "shading went negative at pressure {k}");
            last = now;
        }
        assert!(last > 0, "a buried cell went perfectly dark");
        // Nothing silly gets past it either.
        for p in [i32::MIN, -1, i32::MAX] {
            for l in [i32::MIN, -1, 0, Q10_ONE, i32::MAX] {
                let v = shaded(l, p, &on);
                assert!(v <= l.max(0) || l < 0, "shading brightened from ({l}, {p})");
            }
        }
    }
}
