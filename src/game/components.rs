//! Gameplay components. All of them are plain markers — gameplay *data* that
//! has a single owner (the snake's segment order, the score) lives in
//! resources instead; see `resources.rs` for the rationale.

use bevy::prelude::*;

/// Marker for the snake's head segment. The head also carries
/// [`SnakeSegment`].
#[derive(Component, Debug, Default)]
pub struct SnakeHead;

/// Marker for every snake segment, head included.
#[derive(Component, Debug, Default)]
pub struct SnakeSegment;

/// Marker for the food pellet. There is exactly one; eating it relocates the
/// same entity instead of despawning/respawning.
#[derive(Component, Debug, Default)]
pub struct Food;

/// Cardinal movement direction on the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveDirection {
    Up,
    Down,
    Left,
    Right,
}

impl MoveDirection {
    /// Grid-cell offset of one step in this direction.
    pub fn delta(self) -> IVec2 {
        match self {
            Self::Up => IVec2::Y,
            Self::Down => IVec2::NEG_Y,
            Self::Left => IVec2::NEG_X,
            Self::Right => IVec2::X,
        }
    }

    /// The 180° reverse of this direction.
    pub fn opposite(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}
