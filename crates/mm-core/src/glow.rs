//! The far sight: a coarse lattice of who is glowing where.
//!
//! [`crate::neighbours::glow_reading`] is the near sense, and it is a *scan*: it walks every cell
//! inside a box of side `2 * em_range + 1` and weights each one by distance. That is precise —
//! it resolves a direction to whatever the neighbour index can resolve — and its cost is
//! proportional to the cells in range, so it grows with the square of the range. `SPEC` §17.9
//! is explicit about the consequence: six squares is *"small enough that a slide where everything
//! is watching does not stall"*, and it is a limit on cost rather than on physics.
//!
//! Six squares is not far enough to hunt with. `scenarios/the_scattering.ron` settles near 190
//! cells on 65,536 squares — a mean spacing around nineteen — and `docs/ZOO.md` §6.3 records what
//! that does to the one genome with its senses wired to its thrusters: *"Started twenty squares
//! out, this genome reads a gradient of exactly zero and sits perfectly still while the blind
//! version at least wanders."* The world where eyes should pay is the world its eyes cannot reach
//! across, and raising `em_range` to cover it would be sixteen times the scan on every cell with
//! an eye, every tick.
//!
//! # What this is instead, and why it is nearly free
//!
//! A lattice: the slide divided into blocks of [`GlowConfig::stride`] squares, each holding the
//! summed emission of everything inside it. A long-range reading is then a walk over the handful
//! of *blocks* in reach rather than over the hundreds of cells — the cost stops depending on how
//! crowded the slide is, and depends only on how many blocks a genome asks about.
//!
//! **It costs no new traversal at all.** `CellArena::clear_emission` already walks every cell once
//! a tick, at the one moment in the tick when each cell's emission is the *completed* figure the
//! sense phase has just read and this tick's has not started accumulating (`world.rs`, phase 2b).
//! Filling the lattice there is one add per cell per band inside a loop that is already touching
//! that memory. On a 256-square slide at a stride of eight that is a thousand blocks — eight
//! kilobytes of accumulators, and they stay in cache.
//!
//! # The trade a genome is being offered
//!
//! Not "the same sense, cheaper". A different sense, and the difference is the point:
//!
//! | | near (`glow_reading`) | far (this) |
//! | --- | --- | --- |
//! | resolves | a direction, to the cell | a direction, to the block |
//! | reaches | `em_range`, six squares | as far as the blocks asked for |
//! | costs | the cells in range | the blocks in range |
//!
//! A light-sensitive patch against a compound eye; smell against touch. A genome carrying a
//! photosensor gets both and may use either, which is the first time in this engine that *which
//! sense to spend instructions on* has been a question with two answers.
//!
//! # Accumulated in `i64`
//!
//! Deliberately, and not because a block is expected to overflow an `i32`. A saturating `i32` sum
//! is **order-dependent** — saturate early and later additions are lost — and an order-dependent
//! field is precisely the thing hard rule 6 exists to forbid. The fill is sequential in slot order
//! today, so this changes nothing now; it means the field stays correct if anybody ever fills it
//! from a parallel loop.

use crate::organelle::OrganelleType;
use crate::sensing::ChemReading;

/// How the far sense is laid out and how far it looks.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct GlowConfig {
    /// Squares to a block. The resolution of the far sense, and its whole cost story: a genome
    /// asking about `blocks` blocks sees `stride * blocks` squares for a cost that does not
    /// depend on the stride at all.
    ///
    /// Eight, which is one block per two body-lengths at the sizes a grown slide settles at, and
    /// which puts `the_scattering`'s nineteen-square spacing at between two and three blocks — so
    /// the nearest neighbour is a block or two away rather than lost in the same one.
    pub stride: i32,
    /// How many blocks out the far reading gathers, in each direction. Zero switches the far
    /// sense off and leaves a photosensor with exactly the readings it had before.
    ///
    /// Four, so the reach is thirty-two squares against the near sense's six — far enough to
    /// cross the gap between neighbours on a sparse slide, and a walk of eighty-one blocks rather
    /// than however many cells happen to be standing there.
    pub blocks: i32,
}

impl Default for GlowConfig {
    fn default() -> Self {
        GlowConfig {
            stride: 8,
            blocks: 4,
        }
    }
}

/// Summed emission per block per band, rebuilt every tick.
///
/// Scratch, on the same terms as `World::crowding` and `metabolism::Capacities`: derived fresh
/// from the cells each tick, so two worlds differing only in what is left here are the same
/// world. It is excluded from equality, hashing and snapshots, and hard rule 7 gains no surface.
#[derive(Clone, Default, Debug)]
pub struct GlowField {
    stride: i32,
    cols: i32,
    rows: i32,
    /// Band-major: `band * cols * rows + row * cols + col`.
    power: Vec<i64>,
}

impl GlowField {
    /// Sized for a slide. Cheap enough to call whenever the slide changes shape.
    #[must_use]
    pub fn new(width: u32, height: u32, stride: i32) -> GlowField {
        let stride = stride.max(1);
        let cols = (width as i32).div_euclid(stride).max(1);
        let rows = (height as i32).div_euclid(stride).max(1);
        GlowField {
            stride,
            cols,
            rows,
            power: vec![0; (cols * rows) as usize * OrganelleType::EM_BANDS],
        }
    }

    /// Whether this field is laid out for the slide and stride it is about to be used with.
    ///
    /// Asked rather than assumed because both can change under it — a scenario is opened, the
    /// slide is resized, a ruleset moves the stride — and a field sized for the old one would
    /// index into the wrong blocks rather than fail.
    #[must_use]
    pub fn fits(&self, width: u32, height: u32, stride: i32) -> bool {
        let stride = stride.max(1);
        self.stride == stride
            && self.cols == (width as i32).div_euclid(stride).max(1)
            && self.rows == (height as i32).div_euclid(stride).max(1)
    }

    pub fn clear(&mut self) {
        self.power.fill(0);
    }

    /// Add one cell's completed emission to the block it stands in.
    ///
    /// Called from `CellArena::clear_emission`, which is the pass that already walks every cell
    /// holding exactly this figure. Out-of-range squares are dropped rather than clamped: a cell
    /// off the slide is not somewhere the lattice has a block for, and folding it into the edge
    /// would put light where nothing is standing.
    pub fn add(&mut self, sx: i32, sy: i32, band: usize, amount: i32) {
        if amount <= 0 {
            return;
        }
        let (col, row) = (sx.div_euclid(self.stride), sy.div_euclid(self.stride));
        if col < 0 || row < 0 || col >= self.cols || row >= self.rows {
            return;
        }
        let band = band % OrganelleType::EM_BANDS;
        let at = band as i32 * self.cols * self.rows + row * self.cols + col;
        if let Some(slot) = self.power.get_mut(at as usize) {
            *slot += i64::from(amount);
        }
    }

    /// What a cell at `(sx, sy)` sees of one band, out to `blocks` blocks.
    ///
    /// **The same shape and the same units as [`crate::neighbours::glow_reading`]**, deliberately:
    /// a magnitude and two gradient components, weighted by inverse square distance, so a genome
    /// that already knows how to steer by the near sense steers by this one with the same four
    /// instructions. What differs is where the distance is measured to — a block's centre rather
    /// than a cell — which is exactly the imprecision being traded for the range.
    ///
    /// The cell's own block is included. It is a sum over everything standing there and the cell
    /// cannot be separated out of it without knowing which contribution was its own, which is a
    /// per-cell fact a lattice has deliberately thrown away. A cell therefore reads a little of
    /// its own light at zero distance — the same thing a real photosensor on a glowing body does.
    #[must_use]
    pub fn reading(&self, sx: i32, sy: i32, band: usize, blocks: i32) -> ChemReading {
        if blocks <= 0 || self.power.is_empty() {
            return ChemReading::default();
        }
        let band = band % OrganelleType::EM_BANDS;
        let base = band as i32 * self.cols * self.rows;
        let (col, row) = (sx.div_euclid(self.stride), sy.div_euclid(self.stride));
        let (mut total, mut gx, mut gy) = (0i64, 0i64, 0i64);
        // In squares, so the gradient this returns is in the same distance unit the near sense
        // reports and a genome can add the two without a conversion nobody would remember.
        let step = i64::from(self.stride);
        for dr in -blocks..=blocks {
            for dc in -blocks..=blocks {
                let (c, r) = (col + dc, row + dr);
                if c < 0 || r < 0 || c >= self.cols || r >= self.rows {
                    continue;
                }
                let power = self.power[(base + r * self.cols + c) as usize];
                if power <= 0 {
                    continue;
                }
                let (dx, dy) = (i64::from(dc) * step, i64::from(dr) * step);
                // A block's own square as the floor, matching the near sense's "closer than one
                // square is simply touching" — here the unit of closeness is a block.
                let d2 = (dx * dx + dy * dy).max(step * step);
                let seen = (power * step * step) / d2;
                total += seen;
                gx += (seen * dx) / step;
                gy += (seen * dy) / step;
            }
        }
        ChemReading {
            concentration: crate::fixed::sat_i32(total),
            gradient_x: crate::fixed::sat_i32(gx),
            gradient_y: crate::fixed::sat_i32(gy),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A block holds what is standing in it, and nothing that is not.
    #[test]
    fn a_block_gathers_its_own_square_and_no_other() {
        let mut f = GlowField::new(64, 64, 8);
        f.add(3, 3, 0, 100);
        f.add(11, 3, 0, 7);
        // Read from inside the first block with a reach of zero blocks beyond it: only its own.
        let here = f.reading(3, 3, 0, 1);
        let far_only = {
            let mut g = GlowField::new(64, 64, 8);
            g.add(11, 3, 0, 7);
            g.reading(3, 3, 0, 1)
        };
        assert!(here.concentration > far_only.concentration, "the near block was not counted");
        // Out of range entirely: nothing.
        let mut empty = GlowField::new(64, 64, 8);
        empty.add(60, 60, 0, 1000);
        assert_eq!(empty.reading(3, 3, 0, 1).concentration, 0, "saw across the slide at one block");
    }

    /// The gradient points at the crowd, which is the whole reason to read it.
    #[test]
    fn the_gradient_points_where_the_glow_is() {
        let mut f = GlowField::new(128, 128, 8);
        // A crowd well to the east of a reader at (8, 8) — three blocks out, inside a reach of
        // four and far outside the near sense's six squares.
        for x in 32..40 {
            f.add(x, 8, 0, 500);
        }
        let r = f.reading(8, 8, 0, 4);
        assert!(r.concentration > 0, "nothing was seen at three blocks");
        assert!(r.gradient_x > 0, "the gradient did not point east: {r:?}");
        assert_eq!(r.gradient_y, 0, "a crowd due east tilted the reading north or south");
    }

    /// The point of the whole thing: it sees what the near sense cannot.
    ///
    /// Twenty squares is `the_scattering`'s mean spacing and `docs/ZOO.md` §6.3's exact
    /// complaint — "Started twenty squares out, this genome reads a gradient of exactly zero".
    #[test]
    fn it_reaches_past_where_the_near_sense_gives_up() {
        let mut f = GlowField::new(128, 128, 8);
        f.add(28, 8, 0, 400);
        let r = f.reading(8, 8, 0, 4);
        assert!(
            r.concentration > 0 && r.gradient_x > 0,
            "twenty squares out is still blind: {r:?}"
        );
    }

    /// Off is off: a world that has not asked for a far sense reads exactly zero, which is what
    /// every genome written before ISA 16 gets.
    #[test]
    fn zero_blocks_is_no_sense_at_all() {
        let mut f = GlowField::new(64, 64, 8);
        f.add(3, 3, 0, 1000);
        assert_eq!(f.reading(3, 3, 0, 0), ChemReading::default());
    }

    /// Bands do not leak into one another.
    #[test]
    fn a_band_is_its_own_field() {
        let mut f = GlowField::new(64, 64, 8);
        f.add(3, 3, 0, 900);
        assert!(f.reading(3, 3, 0, 1).concentration > 0);
        assert_eq!(f.reading(3, 3, 1, 1).concentration, 0, "band 0 was visible on band 1");
    }

    /// Resizing is noticed rather than assumed — a field sized for another slide would index
    /// into the wrong blocks rather than fail.
    #[test]
    fn a_field_knows_when_it_no_longer_fits() {
        let f = GlowField::new(64, 64, 8);
        assert!(f.fits(64, 64, 8));
        assert!(!f.fits(128, 64, 8), "a wider slide was accepted");
        assert!(!f.fits(64, 64, 16), "a different stride was accepted");
    }
}
