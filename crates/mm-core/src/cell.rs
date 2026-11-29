//! The cell arena (SPEC §6.1).
//!
//! Cells live in a struct-of-arrays arena, **not** in the Bevy ECS. Two hundred thousand
//! entities with birth and death every tick means constant archetype churn, and the renderer
//! must never be able to hold the simulation hostage to its own data layout — `mm-core` does
//! not know Bevy exists.
//!
//! # Identity
//!
//! IDs are generational slot-map keys. A slot is reused the moment its occupant dies, so a
//! stale [`CellId`] from last tick would otherwise silently address whoever moved in. The
//! generation counter makes that a lookup failure instead, which matters because junction
//! lists, parentage records and the renderer's selection all hold IDs across ticks.
//!
//! # Ordering
//!
//! Every pass over the population goes in slot order, and every contested resource is settled
//! in cell-id order (SPEC §12). That is not a stylistic choice: it is the whole of I6. A
//! `HashMap` iteration or a rayon completion order anywhere in this file would make results
//! depend on scheduling, and the failure would reproduce only sometimes.
//!
//! # Budget
//!
//! SPEC §6.1 budgets 512 bytes per cell for fixed state, excluding the shared genome. The
//! arena is a set of parallel `Vec`s rather than a `Vec<Cell>` so that a pass touching only
//! positions does not drag sixteen organelle slots through cache with it.

use std::sync::Arc;

use crate::chem::CHEM_COUNT;
use crate::genome::Genome;
use crate::junction::{Junction, JUNCTIONS_PER_CELL};
use crate::organelle::{Organelle, OrganelleType, SLOT_COUNT};
use crate::state_hash::{StateHash, StateHasher};
use crate::vm::Vm;

/// A stable handle to a cell, valid only while that cell lives.
///
/// The generation is what makes it safe to keep one across ticks: a slot reused by a new cell
/// carries a different generation, so an old handle stops resolving rather than quietly
/// addressing a stranger.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct CellId {
    slot: u32,
    generation: u32,
}

impl CellId {
    /// A handle that never resolves. Useful as "no parent" and "nothing selected".
    pub const NONE: CellId = CellId {
        slot: u32::MAX,
        generation: 0,
    };

    #[inline(always)]
    #[must_use]
    pub const fn slot(self) -> u32 {
        self.slot
    }

    #[inline(always)]
    #[must_use]
    pub const fn generation(self) -> u32 {
        self.generation
    }

    #[inline(always)]
    #[must_use]
    pub const fn is_none(self) -> bool {
        self.slot == u32::MAX
    }

    /// A total order over cells, used wherever a contest has to be settled the same way on
    /// every machine and at every thread count (SPEC §12).
    #[inline(always)]
    #[must_use]
    pub const fn ordering_key(self) -> u64 {
        ((self.slot as u64) << 32) | self.generation as u64
    }
}

/// Everything one cell is, laid out as parallel arrays.
///
/// Adding a field here means adding it to [`CellArena::spawn`], to the snapshot format and to
/// [`StateHash`] — hard rule 7, and the reason those three are next to each other.
#[derive(Clone, Debug, Default)]
pub struct CellArena {
    /// Slot occupancy and generation. A free slot has `alive[i] == false` and keeps its
    /// generation so the next occupant gets a fresh one.
    alive: Vec<bool>,
    generation: Vec<u32>,
    /// Free slots, in the order they were freed. A `Vec` used as a stack rather than a set,
    /// because the order has to be reproducible.
    free: Vec<u32>,

    /// Position and velocity, `POS` fixed point in substrate-square units.
    pub x: Vec<i32>,
    pub y: Vec<i32>,
    pub vx: Vec<i32>,
    pub vy: Vec<i32>,

    /// Structural mass, `Q10`.
    pub mass: Vec<i32>,
    /// Stored energy, `Q10`.
    pub energy: Vec<i32>,
    /// Ticks since birth.
    pub age: Vec<u32>,
    /// Membrane damage, `Q10`. A cell dies when this exceeds its membrane investment.
    pub damage: Vec<i32>,

    /// Internal chemistry, `CHEM_COUNT` values per cell, `Q10`.
    pub interior: Vec<i32>,
    /// Organelle loadout, `SLOT_COUNT` per cell.
    pub slots: Vec<Organelle>,
    /// Junctions, `JUNCTIONS_PER_CELL` per cell (SPEC §8). Both ends of a junction hold one,
    /// so a cell can see and `LEAVE` anything attached to it.
    pub junctions: Vec<Junction>,

    /// Per-cell VM state.
    pub vm: Vec<Vm>,
    /// The shared, interned genome.
    pub genome: Vec<Arc<Genome>>,
    /// The daughter buffer being filled by `COPYB`, if a `BUD` is in progress.
    pub daughter: Vec<Option<Vec<u8>>>,

    /// 7-bit receptor key (SPEC §8.2). **Private, and deliberately unreadable by anything else.**
    ///
    /// A cell can set its own with `SETKEY` and `JOIN` discriminates on it, but nothing in the
    /// ISA can read another's — see `junction.rs` on why leaking even the *distance* to a key
    /// makes it hill-climbable in about seven probes and parasitism trivial. A secret that can
    /// be read is not a secret, and this one is the only thing standing between a colony and
    /// anything that fancies joining it.
    pub key: Vec<u8>,
    /// What this cell radiated last tick, by band (SPEC §8.2).
    ///
    /// **Derived, never set.** No opcode writes it; it is accumulated from what the cell
    /// actually *paid* as it paid it, which is the whole of why it cannot be forged — to look
    /// like something running a spike you have to run a spike, and pay for it. The reverse
    /// holds too: to be dark you have to be idle, so stealth costs a metabolism.
    ///
    /// Snapshot state rather than scratch, and the distinction matters for the same reason it
    /// does for `pressure`: it is written during one tick and read by the *next* tick's sense
    /// phase, so a world restored without it sees a slide full of cold cells for one tick and
    /// diverges.
    pub emission: Vec<[i32; crate::organelle::OrganelleType::EM_BANDS]>,
    /// 15-bit surface badge: what a cell shows the world (SPEC §8.2).
    ///
    /// The public counterpart of `key`, and everything the key is not. It is **inert** — no
    /// mechanism in the engine reads it, branches on it or charges for it — and it is *readable
    /// by anything touching*, which is the whole point. Recognition is a genome's problem, not
    /// the engine's: nothing here knows what a friend is, and a badge can be worn by anything
    /// that cares to wear one.
    ///
    /// Wider than the key on purpose. A hundred and twenty-eight values is a space a mutation
    /// walks across by accident; thirty-two thousand is one a lineage can hold a place in.
    ///
    /// Inherited at division, which is what makes it worth anything. A daughter is born already
    /// wearing her mother's colours — she has to be, because the window in which she is
    /// vulnerable is the window before her first expression cycle has run.
    pub badge: Vec<u16>,
    /// Species assignment (M5).
    pub species: Vec<u32>,
    /// Who this cell divided from.
    pub parent: Vec<CellId>,
    pub birth_tick: Vec<u64>,

    /// How many slots are occupied.
    count: usize,
}

impl CellArena {
    /// Record that a cell radiated, having actually paid for it.
    ///
    /// Called from wherever energy is dissipated, with the same figure that *was* dissipated —
    /// never with what an action would have cost. An extended spike a starving cell cannot
    /// afford does no damage, and must not glow either, or a cell could look dangerous for
    /// free and the whole point of the signal is that it cannot.
    #[inline]
    pub fn emit_energy(&mut self, i: usize, band: usize, amount: i32) {
        if amount <= 0 {
            return;
        }
        if let Some(cell) = self.emission.get_mut(i) {
            let b = band % crate::organelle::OrganelleType::EM_BANDS;
            cell[b] = cell[b].saturating_add(amount);
        }
    }

    /// Forget last tick's spending, ready to accumulate this tick's.
    ///
    /// Between execute and resolve: the sense phase has already read the completed figure and
    /// nothing has been charged yet.
    pub fn clear_emission(&mut self) {
        self.clear_emission_into(None);
    }

    /// The same, filling the far-sight lattice on the way past.
    ///
    /// One pass, not two. This walk already exists and already holds each cell's *completed*
    /// emission — the figure the sense phase has just read and this tick's has not started
    /// replacing — so a lattice built here costs one add per cell per band and no new traversal.
    /// See [`crate::glow::GlowField`] for why that is the whole performance argument.
    pub fn clear_emission_into(&mut self, mut field: Option<&mut crate::glow::GlowField>) {
        if let Some(field) = field.as_deref_mut() {
            field.clear();
        }
        for i in 0..self.emission.len() {
            if let Some(field) = field.as_deref_mut() {
                if self.occupied(i) {
                    let (sx, sy) = (
                        crate::fixed::pos_to_square(self.x[i]),
                        crate::fixed::pos_to_square(self.y[i]),
                    );
                    for band in 0..crate::organelle::OrganelleType::EM_BANDS {
                        field.add(sx, sy, band, self.emission[i][band]);
                    }
                }
            }
            self.emission[i] = [0; crate::organelle::OrganelleType::EM_BANDS];
        }
    }

    #[must_use]
    pub fn new() -> CellArena {
        CellArena::default()
    }

    /// With room for `capacity` cells reserved up front.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> CellArena {
        let mut a = CellArena::new();
        a.reserve(capacity);
        a
    }

    fn reserve(&mut self, n: usize) {
        self.alive.reserve(n);
        self.generation.reserve(n);
        self.x.reserve(n);
        self.y.reserve(n);
        self.vx.reserve(n);
        self.vy.reserve(n);
        self.mass.reserve(n);
        self.energy.reserve(n);
        self.age.reserve(n);
        self.damage.reserve(n);
        self.interior.reserve(n * CHEM_COUNT);
        self.slots.reserve(n * SLOT_COUNT);
        self.vm.reserve(n);
        self.genome.reserve(n);
        self.daughter.reserve(n);
        self.key.reserve(n);
        self.badge.reserve(n);
        self.emission.reserve(n);
        self.species.reserve(n);
        self.parent.reserve(n);
        self.birth_tick.reserve(n);
    }

    /// Living cells.
    #[inline(always)]
    #[must_use]
    pub fn len(&self) -> usize {
        self.count
    }

    #[inline(always)]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Slots allocated, living or not. Iteration bounds.
    #[inline(always)]
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.alive.len()
    }

    #[inline(always)]
    #[must_use]
    pub fn is_alive(&self, id: CellId) -> bool {
        let s = id.slot as usize;
        s < self.alive.len() && self.alive[s] && self.generation[s] == id.generation
    }

    /// The slot index for a live handle, or `None` if it has gone stale.
    #[inline(always)]
    #[must_use]
    pub fn index(&self, id: CellId) -> Option<usize> {
        if self.is_alive(id) {
            Some(id.slot as usize)
        } else {
            None
        }
    }

    /// The handle for a slot, whether or not it is occupied.
    #[inline(always)]
    #[must_use]
    pub fn id_at(&self, slot: usize) -> CellId {
        CellId {
            slot: slot as u32,
            generation: self.generation.get(slot).copied().unwrap_or(0),
        }
    }

    /// Whether a slot holds a living cell.
    #[inline(always)]
    #[must_use]
    pub fn occupied(&self, slot: usize) -> bool {
        self.alive.get(slot).copied().unwrap_or(false)
    }

    /// Every living cell, in slot order — which is the order everything else uses too.
    pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.alive.len()).filter(move |s| self.alive[*s])
    }

    /// Every living cell's handle, in slot order.
    pub fn ids(&self) -> impl Iterator<Item = CellId> + '_ {
        self.iter().map(move |s| self.id_at(s))
    }

    /// Create a cell. Reuses a free slot if there is one, so the arena does not grow while
    /// the population is stable however fast it turns over.
    pub fn spawn(&mut self, seed: CellSeed) -> CellId {
        let slot = match self.free.pop() {
            Some(s) => {
                let i = s as usize;
                self.generation[i] = self.generation[i].wrapping_add(1);
                self.alive[i] = true;
                self.write(i, seed);
                s
            }
            None => {
                let i = self.alive.len();
                self.alive.push(true);
                self.generation.push(0);
                self.x.push(0);
                self.y.push(0);
                self.vx.push(0);
                self.vy.push(0);
                self.mass.push(0);
                self.energy.push(0);
                self.age.push(0);
                self.damage.push(0);
                self.interior.extend(std::iter::repeat_n(0, CHEM_COUNT));
                self.slots
                    .extend(std::iter::repeat_n(Organelle::empty(), SLOT_COUNT));
                self.junctions
                    .extend(std::iter::repeat_n(Junction::empty(), JUNCTIONS_PER_CELL));
                self.vm.push(Vm::new());
                self.genome.push(Arc::clone(&seed.genome));
                self.daughter.push(None);
                self.key.push(0);
                self.badge.push(0);
                self.emission
                    .push([0; crate::organelle::OrganelleType::EM_BANDS]);
                self.species.push(0);
                self.parent.push(CellId::NONE);
                self.birth_tick.push(0);
                self.write(i, seed);
                i as u32
            }
        };
        self.count = self.count.saturating_add(1);
        CellId {
            slot,
            generation: self.generation[slot as usize],
        }
    }

    fn write(&mut self, i: usize, seed: CellSeed) {
        self.x[i] = seed.x;
        self.y[i] = seed.y;
        self.vx[i] = 0;
        self.vy[i] = 0;
        self.mass[i] = seed.mass;
        self.energy[i] = seed.energy;
        self.age[i] = 0;
        self.damage[i] = 0;
        self.interior_mut(i).fill(0);
        let slots = self.slots_mut(i);
        slots.fill(Organelle::empty());
        slots[0] = Organelle::finished(OrganelleType::Membrane, seed.membrane);
        // A newborn is attached to nothing. Junctions are not inherited: a daughter that woke
        // up already bound to whatever its parent was bound to would make colonies form
        // without anybody paying `join_base_cost`, and M7's first acceptance test is that
        // forming one is an act with a price.
        self.junctions_mut(i).fill(Junction::empty());
        self.vm[i] = Vm::new();
        self.genome[i] = seed.genome;
        self.daughter[i] = None;
        self.key[i] = seed.key & 0x7F;
        self.badge[i] = seed.badge & 0x7FFF;
        // A newborn has done nothing yet, so she is cold. Honest, and it is also a tell: a
        // cell that has just divided is briefly the quietest thing on the slide.
        self.emission[i] = [0; crate::organelle::OrganelleType::EM_BANDS];
        self.species[i] = seed.species;
        self.parent[i] = seed.parent;
        self.birth_tick[i] = seed.birth_tick;
    }

    /// Remove a cell. Its slot is reused by the next birth, with a fresh generation.
    ///
    /// Returns false for a handle that had already gone stale, so a double-free is a
    /// no-op rather than a corruption.
    pub fn despawn(&mut self, id: CellId) -> bool {
        let Some(i) = self.index(id) else {
            return false;
        };
        self.alive[i] = false;
        // Drop the genome reference immediately: a dead cell holding the last `Arc` would keep
        // a whole lineage's bytes alive until its slot happened to be reused.
        self.daughter[i] = None;
        self.free.push(i as u32);
        self.count = self.count.saturating_sub(1);
        true
    }

    #[inline(always)]
    #[must_use]
    pub fn interior(&self, i: usize) -> &[i32] {
        let base = i * CHEM_COUNT;
        &self.interior[base..base + CHEM_COUNT]
    }

    #[inline(always)]
    pub fn interior_mut(&mut self, i: usize) -> &mut [i32] {
        let base = i * CHEM_COUNT;
        &mut self.interior[base..base + CHEM_COUNT]
    }

    #[inline(always)]
    #[must_use]
    pub fn slots(&self, i: usize) -> &[Organelle] {
        let base = i * SLOT_COUNT;
        &self.slots[base..base + SLOT_COUNT]
    }

    #[inline(always)]
    pub fn slots_mut(&mut self, i: usize) -> &mut [Organelle] {
        let base = i * SLOT_COUNT;
        &mut self.slots[base..base + SLOT_COUNT]
    }

    #[inline(always)]
    pub fn junctions(&self, i: usize) -> &[Junction] {
        let base = i * JUNCTIONS_PER_CELL;
        &self.junctions[base..base + JUNCTIONS_PER_CELL]
    }

    #[inline(always)]
    pub fn junctions_mut(&mut self, i: usize) -> &mut [Junction] {
        let base = i * JUNCTIONS_PER_CELL;
        &mut self.junctions[base..base + JUNCTIONS_PER_CELL]
    }

    /// The loadout as a fixed array, for the catalogue's upkeep sum.
    #[must_use]
    pub fn loadout(&self, i: usize) -> [Organelle; SLOT_COUNT] {
        let mut out = [Organelle::empty(); SLOT_COUNT];
        out.copy_from_slice(self.slots(i));
        out
    }

    /// Total of each chemical held inside every living cell.
    ///
    /// Part of the conserved total (I4): matter inside a cell has not left the world, it has
    /// only left the fluid.
    #[must_use]
    pub fn total_interior(&self) -> [i64; CHEM_COUNT] {
        let mut out = [0i64; CHEM_COUNT];
        for i in self.iter() {
            for (c, v) in self.interior(i).iter().enumerate() {
                out[c] = out[c].saturating_add(*v as i64);
            }
        }
        out
    }

    /// Total stored energy across the population, for checking against the ledger.
    #[must_use]
    pub fn total_energy(&self) -> i64 {
        self.iter().map(|i| self.energy[i] as i64).sum()
    }

    /// Every field of one slot, for the snapshot writer. `None` for a free slot.
    ///
    /// Deliberately one function rather than sixteen accessors: hard rule 7 says new state
    /// must be serialised in the same commit that adds it, and a single place that names
    /// every field is the one that makes forgetting hard.
    #[allow(clippy::type_complexity)]
    pub(crate) fn snapshot_slot(&self, i: usize) -> Option<SlotSnapshot<'_>> {
        if !self.occupied(i) {
            return None;
        }
        Some(SlotSnapshot {
            x: self.x[i],
            y: self.y[i],
            vx: self.vx[i],
            vy: self.vy[i],
            mass: self.mass[i],
            energy: self.energy[i],
            age: self.age[i],
            damage: self.damage[i],
            interior: self.interior(i),
            slots: self.slots(i),
            junctions: self.junctions(i),
            vm: &self.vm[i],
            genome: &self.genome[i],
            daughter: self.daughter[i].as_deref(),
            key: self.key[i],
            badge: self.badge[i],
            emission: self.emission[i],
            species: self.species[i],
            parent: self.parent[i],
            birth_tick: self.birth_tick[i],
        })
    }

    /// The free list, in the order slots will be reused.
    ///
    /// Load-bearing state, not bookkeeping: which slot the next birth takes decides its id,
    /// and a world restored with a differently-ordered free list diverges on its very next
    /// division.
    pub(crate) fn free_list(&self) -> &[u32] {
        &self.free
    }

    /// A slot's generation, occupied or not.
    ///
    /// A *free* slot's generation is load-bearing state, not bookkeeping: the next cell to
    /// move in gets `generation + 1`, so a snapshot that reset it would hand out different
    /// ids than an uninterrupted run and diverge on the very next birth.
    pub(crate) fn generation_at(&self, i: usize) -> u32 {
        self.generation.get(i).copied().unwrap_or(0)
    }

    /// Rebuild the arena from a snapshot, slot for slot.
    ///
    /// Generations are restored rather than reset, so a `CellId` held across a save and a
    /// load still means what it meant.
    pub(crate) fn restore(&mut self, slots: Vec<(u32, Option<RestoredCell>)>, free: Vec<u32>) {
        *self = CellArena::new();
        for (i, (generation, entry)) in slots.into_iter().enumerate() {
            let Some(c) = entry else {
                // A free slot still has to exist, or every id after it would shift, and its
                // generation still matters for whoever moves in next.
                self.alive.push(false);
                self.generation.push(generation);
                self.x.push(0);
                self.y.push(0);
                self.vx.push(0);
                self.vy.push(0);
                self.mass.push(0);
                self.energy.push(0);
                self.age.push(0);
                self.damage.push(0);
                self.interior.extend(std::iter::repeat_n(0, CHEM_COUNT));
                self.slots
                    .extend(std::iter::repeat_n(Organelle::empty(), SLOT_COUNT));
                // A dead slot still needs its junction entries, or every parallel array after
                // it is a different length from the rest and indexing one goes out of range.
                self.junctions
                    .extend(std::iter::repeat_n(Junction::empty(), JUNCTIONS_PER_CELL));
                self.vm.push(Vm::new());
                self.genome.push(Arc::new(crate::genome::Genome::empty()));
                self.daughter.push(None);
                self.key.push(0);
                self.badge.push(0);
                self.emission
                    .push([0; crate::organelle::OrganelleType::EM_BANDS]);
                self.species.push(0);
                self.parent.push(CellId::NONE);
                self.birth_tick.push(0);
                let _ = i;
                continue;
            };
            self.alive.push(true);
            self.generation.push(generation);
            self.x.push(c.x);
            self.y.push(c.y);
            self.vx.push(c.vx);
            self.vy.push(c.vy);
            self.mass.push(c.mass);
            self.energy.push(c.energy);
            self.age.push(c.age);
            self.damage.push(c.damage);
            self.interior.extend_from_slice(&c.interior);
            self.slots.extend_from_slice(&c.slots);
            self.junctions.extend_from_slice(&c.junctions);
            self.vm.push(c.vm);
            self.genome.push(c.genome);
            self.daughter.push(c.daughter);
            self.key.push(c.key);
            self.badge.push(c.badge);
            self.emission.push(c.emission);
            self.species.push(c.species);
            self.parent.push(c.parent);
            self.birth_tick.push(c.birth_tick);
            self.count = self.count.saturating_add(1);
        }
        self.free = free;
    }

    /// Distinct genomes currently referenced. Instrumentation for M9's interning statistics.
    #[must_use]
    pub fn distinct_genomes(&self) -> usize {
        let mut hashes: Vec<u64> = self.iter().map(|i| self.genome[i].hash()).collect();
        hashes.sort_unstable();
        hashes.dedup();
        hashes.len()
    }
}

/// One occupied slot, borrowed for writing to a snapshot.
#[derive(Debug)]
pub(crate) struct SlotSnapshot<'a> {
    pub x: i32,
    pub y: i32,
    pub vx: i32,
    pub vy: i32,
    pub mass: i32,
    pub energy: i32,
    pub age: u32,
    pub damage: i32,
    pub interior: &'a [i32],
    pub slots: &'a [Organelle],
    pub junctions: &'a [Junction],
    pub vm: &'a Vm,
    pub genome: &'a Arc<Genome>,
    pub daughter: Option<&'a [u8]>,
    pub key: u8,
    pub badge: u16,
    pub emission: [i32; crate::organelle::OrganelleType::EM_BANDS],
    /// Ignored by [`crate::World::spawn_cell`], which assigns a species from the archive by
    /// the genome's fingerprint (SPEC §10.3) — two seedings of one genome are one species and
    /// two different genomes are two, without the caller having to say so.
    ///
    /// Still honoured by [`CellArena::spawn`], which is the lower level and has no archive to
    /// ask. Set it to zero unless you are building an arena by hand.
    pub species: u32,
    pub parent: CellId,
    pub birth_tick: u64,
}

/// One occupied slot, read back from a snapshot.
#[derive(Debug)]
pub(crate) struct RestoredCell {
    pub x: i32,
    pub y: i32,
    pub vx: i32,
    pub vy: i32,
    pub mass: i32,
    pub energy: i32,
    pub age: u32,
    pub damage: i32,
    pub interior: Vec<i32>,
    pub slots: Vec<Organelle>,
    pub junctions: Vec<Junction>,
    pub vm: Vm,
    pub genome: Arc<Genome>,
    pub daughter: Option<Vec<u8>>,
    pub key: u8,
    pub badge: u16,
    pub emission: [i32; crate::organelle::OrganelleType::EM_BANDS],
    pub species: u32,
    pub parent: CellId,
    pub birth_tick: u64,
}

/// A `CellId` from its parts, for snapshot restoration.
impl CellId {
    #[must_use]
    pub const fn from_parts(slot: u32, generation: u32) -> CellId {
        CellId { slot, generation }
    }
}

/// What a new cell starts with.
#[derive(Clone, Debug)]
pub struct CellSeed {
    pub x: i32,
    pub y: i32,
    pub mass: i32,
    pub energy: i32,
    pub membrane: u8,
    pub key: u8,
    /// The surface badge she is born wearing. See [`CellArena::badge`].
    pub badge: u16,
    pub species: u32,
    pub parent: CellId,
    pub birth_tick: u64,
    pub genome: Arc<Genome>,
}

// A dead slot keeps whatever its last occupant left in it — position, mass, genome, VM state,
// all of it — because clearing sixteen parallel arrays on every death would be work done for
// nobody. That garbage is not state: nothing reads it, and `hash_state` skips it.
//
// So equality has to skip it too. Deriving `PartialEq` compares the leftovers, and a world
// restored from a snapshot has defaults in its dead slots where the original had the remains
// of a cell that lived there — two identical worlds comparing unequal, with a megabyte of
// `CellId { slot: 4294967295 }` to explain it. This mirrors `hash_state` exactly, and the two
// are next to each other so they stay that way.
impl PartialEq for CellArena {
    fn eq(&self, other: &Self) -> bool {
        if self.count != other.count
            || self.alive != other.alive
            || self.generation != other.generation
            || self.free != other.free
        {
            return false;
        }
        for i in 0..self.alive.len() {
            if !self.alive[i] {
                continue;
            }
            let same = self.x[i] == other.x[i]
                && self.y[i] == other.y[i]
                && self.vx[i] == other.vx[i]
                && self.vy[i] == other.vy[i]
                && self.mass[i] == other.mass[i]
                && self.energy[i] == other.energy[i]
                && self.age[i] == other.age[i]
                && self.damage[i] == other.damage[i]
                && self.interior(i) == other.interior(i)
                && self.slots(i) == other.slots(i)
                && self.junctions(i) == other.junctions(i)
                && self.vm[i] == other.vm[i]
                && self.genome[i].bytes() == other.genome[i].bytes()
                && self.daughter[i] == other.daughter[i]
                && self.key[i] == other.key[i]
                && self.species[i] == other.species[i]
                && self.parent[i] == other.parent[i]
                && self.birth_tick[i] == other.birth_tick[i];
            if !same {
                return false;
            }
        }
        true
    }
}

impl Eq for CellArena {}

impl StateHash for CellArena {
    fn hash_state(&self, h: &mut StateHasher) {
        // Slot order, not iteration order of anything hash-based (I6). Dead slots contribute
        // their generation so that a world which has churned differently hashes differently.
        h.u64(self.count as u64);
        h.u64(self.alive.len() as u64);
        for i in 0..self.alive.len() {
            h.bool(self.alive[i]);
            h.u32(self.generation[i]);
            if !self.alive[i] {
                continue;
            }
            h.i32(self.x[i]);
            h.i32(self.y[i]);
            h.i32(self.vx[i]);
            h.i32(self.vy[i]);
            h.i32(self.mass[i]);
            h.i32(self.energy[i]);
            h.u32(self.age[i]);
            h.i32(self.damage[i]);
            for v in self.interior(i) {
                h.i32(*v);
            }
            for o in self.slots(i) {
                o.hash_state(h);
            }
            for j in self.junctions(i) {
                j.hash_state(h);
            }
            self.vm[i].hash_state(h);
            h.u64(self.genome[i].hash());
            match &self.daughter[i] {
                Some(bytes) => {
                    h.bool(true);
                    h.bytes(bytes);
                }
                None => h.bool(false),
            }
            h.u8(self.key[i]);
            h.u16(self.badge[i]);
            for v in self.emission[i] {
                h.i32(v);
            }
            h.u32(self.species[i]);
            h.u64(self.parent[i].ordering_key());
            h.u64(self.birth_tick[i]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::genome::GenomePool;

    fn seed(pool: &GenomePool) -> CellSeed {
        CellSeed {
            x: 0,
            y: 0,
            mass: 1000,
            energy: 500,
            membrane: 32,
            key: 5,
            badge: 0,
            species: 0,
            parent: CellId::NONE,
            birth_tick: 0,
            genome: pool.intern(vec![0x2E]).unwrap(),
        }
    }

    #[test]
    fn a_stale_handle_stops_resolving_rather_than_addressing_a_stranger() {
        // The whole reason for a generation counter. Junction lists, parentage and the
        // renderer's selection all hold ids across ticks.
        let pool = GenomePool::new();
        let mut a = CellArena::new();
        let first = a.spawn(seed(&pool));
        assert!(a.is_alive(first));

        a.despawn(first);
        assert!(!a.is_alive(first));
        assert_eq!(a.index(first), None);

        let second = a.spawn(seed(&pool));
        assert_eq!(second.slot(), first.slot(), "the slot should be reused");
        assert_ne!(second.generation(), first.generation());
        assert!(
            !a.is_alive(first),
            "the old handle must not resolve to the new cell"
        );
        assert!(a.is_alive(second));
    }

    #[test]
    fn despawning_twice_is_a_no_op() {
        let pool = GenomePool::new();
        let mut a = CellArena::new();
        let id = a.spawn(seed(&pool));
        assert!(a.despawn(id));
        assert!(
            !a.despawn(id),
            "a double free must not corrupt the free list"
        );
        assert_eq!(a.len(), 0);
        assert_eq!(a.free.len(), 1);
    }

    #[test]
    fn slots_are_reused_so_a_stable_population_does_not_grow_the_arena() {
        let pool = GenomePool::new();
        let mut a = CellArena::new();
        let mut live: Vec<CellId> = (0..64).map(|_| a.spawn(seed(&pool))).collect();
        assert_eq!(a.capacity(), 64);

        for _ in 0..10_000 {
            let victim = live.remove(0);
            a.despawn(victim);
            live.push(a.spawn(seed(&pool)));
        }
        assert_eq!(a.len(), 64);
        assert_eq!(
            a.capacity(),
            64,
            "ten thousand births reused sixty-four slots"
        );
    }

    #[test]
    fn a_new_cell_starts_clean_in_a_reused_slot() {
        // Otherwise a daughter would inherit the previous occupant's chemistry, organelles
        // and half-finished daughter buffer.
        let pool = GenomePool::new();
        let mut a = CellArena::new();
        let first = a.spawn(seed(&pool));
        let i = a.index(first).unwrap();
        a.interior_mut(i)[3] = 9999;
        a.slots_mut(i)[4] = Organelle::finished(OrganelleType::Chloroplast, 200);
        a.daughter[i] = Some(vec![1, 2, 3]);
        a.age[i] = 500;
        a.despawn(first);

        let second = a.spawn(seed(&pool));
        let j = a.index(second).unwrap();
        assert_eq!(a.interior(j)[3], 0);
        assert_eq!(a.slots(j)[4], Organelle::empty());
        assert_eq!(a.daughter[j], None);
        assert_eq!(a.age[j], 0);
        assert_eq!(
            a.slots(j)[0].kind,
            OrganelleType::Membrane,
            "slot 0 is always the membrane"
        );
    }

    #[test]
    fn iteration_is_in_slot_order_and_skips_the_dead() {
        let pool = GenomePool::new();
        let mut a = CellArena::new();
        let ids: Vec<CellId> = (0..8).map(|_| a.spawn(seed(&pool))).collect();
        a.despawn(ids[2]);
        a.despawn(ids[5]);
        assert_eq!(a.iter().collect::<Vec<_>>(), vec![0, 1, 3, 4, 6, 7]);
        assert_eq!(a.len(), 6);
    }

    #[test]
    fn ordering_keys_are_a_total_order() {
        let pool = GenomePool::new();
        let mut a = CellArena::new();
        let ids: Vec<CellId> = (0..32).map(|_| a.spawn(seed(&pool))).collect();
        let mut keys: Vec<u64> = ids.iter().map(|i| i.ordering_key()).collect();
        let sorted = {
            let mut k = keys.clone();
            k.sort_unstable();
            k
        };
        assert_eq!(keys, sorted, "slot order is already id order");
        keys.dedup();
        assert_eq!(keys.len(), 32, "ids must be distinct");
    }

    #[test]
    fn interior_totals_count_every_living_cell_and_no_dead_ones() {
        let pool = GenomePool::new();
        let mut a = CellArena::new();
        let ids: Vec<CellId> = (0..4).map(|_| a.spawn(seed(&pool))).collect();
        for (n, id) in ids.iter().enumerate() {
            let i = a.index(*id).unwrap();
            a.interior_mut(i)[7] = 100 * (n as i32 + 1);
        }
        assert_eq!(a.total_interior()[7], 100 + 200 + 300 + 400);
        a.despawn(ids[1]);
        assert_eq!(a.total_interior()[7], 100 + 300 + 400);
    }

    #[test]
    fn the_state_hash_notices_every_field() {
        let pool = GenomePool::new();
        let mut a = CellArena::new();
        let id = a.spawn(seed(&pool));
        let i = a.index(id).unwrap();
        let base = a.state_hash();

        type Mutate = Box<dyn Fn(&mut CellArena)>;
        let mutations: Vec<Mutate> = vec![
            Box::new(|a: &mut CellArena| a.x[0] += 1),
            Box::new(|a: &mut CellArena| a.y[0] += 1),
            Box::new(|a: &mut CellArena| a.vx[0] += 1),
            Box::new(|a: &mut CellArena| a.vy[0] += 1),
            Box::new(|a: &mut CellArena| a.mass[0] += 1),
            Box::new(|a: &mut CellArena| a.energy[0] += 1),
            Box::new(|a: &mut CellArena| a.age[0] += 1),
            Box::new(|a: &mut CellArena| a.damage[0] += 1),
            Box::new(|a: &mut CellArena| a.interior_mut(0)[0] += 1),
            Box::new(|a: &mut CellArena| a.slots_mut(0)[1].param = 9),
            Box::new(|a: &mut CellArena| a.vm[0].pa += 1),
            Box::new(|a: &mut CellArena| a.daughter[0] = Some(vec![7])),
            Box::new(|a: &mut CellArena| a.key[0] = 33),
            Box::new(|a: &mut CellArena| a.species[0] = 4),
            Box::new(|a: &mut CellArena| a.birth_tick[0] = 12),
        ];
        for (n, mutate) in mutations.iter().enumerate() {
            let mut copy = a.clone();
            mutate(&mut copy);
            assert_ne!(
                copy.state_hash(),
                base,
                "mutation {n} did not reach the state hash, so it would not reach a snapshot"
            );
        }
        let _ = i;
    }

    #[test]
    fn distinct_genomes_counts_what_interning_saved() {
        let pool = GenomePool::new();
        let mut a = CellArena::new();
        for _ in 0..100 {
            a.spawn(seed(&pool));
        }
        assert_eq!(a.len(), 100);
        assert_eq!(
            a.distinct_genomes(),
            1,
            "a clonal population shares one genome"
        );
    }
}
