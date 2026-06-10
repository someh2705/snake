//! Logical play-field grid and its mapping into world space.
//!
//! Gameplay runs entirely on integer cell coordinates ([`GridPosition`]);
//! sprites are only moved when a dedicated sync system translates cells to
//! [`Transform`]s. This separation keeps the simulation deterministic and
//! trivially testable — no floating point creeps into the game rules.

use bevy::prelude::*;
use std::time::{SystemTime, UNIX_EPOCH};

/// Position of an entity on the logical grid. `(0, 0)` is the bottom-left
/// cell; `x` grows to the right and `y` grows upward.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GridPosition(pub IVec2);

/// Dimensions of the play field and its mapping into world space.
#[derive(Resource, Debug, Clone)]
pub struct GridConfig {
    /// The board is `cells × cells` large.
    pub cells: i32,
    /// World units (pixels at scale 1.0) per cell.
    pub cell_size: f32,
}

impl Default for GridConfig {
    fn default() -> Self {
        Self {
            cells: 17,
            cell_size: 36.0,
        }
    }
}

impl GridConfig {
    /// Whether `cell` lies inside the play field.
    pub fn contains(&self, cell: IVec2) -> bool {
        cell.x >= 0 && cell.y >= 0 && cell.x < self.cells && cell.y < self.cells
    }

    /// The central cell — used as the snake's spawn point.
    pub fn center(&self) -> IVec2 {
        IVec2::splat(self.cells / 2)
    }

    /// Side length of the whole board in world units.
    pub fn board_size(&self) -> f32 {
        self.cells as f32 * self.cell_size
    }

    /// Maps a grid cell to the world-space center of that cell. The board is
    /// centered on the world origin; `z` selects the render layer.
    pub fn cell_to_world(&self, cell: IVec2, z: f32) -> Vec3 {
        let half = (self.cells - 1) as f32 / 2.0;
        Vec3::new(
            (cell.x as f32 - half) * self.cell_size,
            (cell.y as f32 - half) * self.cell_size,
            z,
        )
    }

    /// Iterates every cell of the board.
    pub fn iter_cells(&self) -> impl Iterator<Item = IVec2> + '_ {
        (0..self.cells).flat_map(move |x| (0..self.cells).map(move |y| IVec2::new(x, y)))
    }
}

/// Tiny xorshift64* PRNG used for food placement.
///
/// Deliberately hand-rolled instead of depending on the `rand` crate: a snake
/// game needs "looks random", not statistical quality, and one fewer
/// dependency keeps the build lean. Never use this for anything serious.
#[derive(Resource, Debug)]
pub struct GridRng(u64);

impl Default for GridRng {
    fn default() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        // xorshift state must never be zero.
        Self(seed | 1)
    }
}

impl GridRng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Returns a pseudo-random index in `0..len`. `len` must be non-zero.
    /// The tiny modulo bias is irrelevant at board-sized ranges.
    pub fn index(&mut self, len: usize) -> usize {
        debug_assert!(len > 0, "GridRng::index called with len == 0");
        (self.next_u64() % len as u64) as usize
    }
}
