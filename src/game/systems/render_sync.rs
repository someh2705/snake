//! Translates logical grid cells into world-space transforms.
//!
//! This is the *only* place where gameplay state turns into visuals. The
//! `Changed<GridPosition>` filter means the system touches exactly the
//! entities that moved this frame (and freshly spawned ones — `Changed`
//! includes `Added`), and nothing else.

use crate::core::grid::{GridConfig, GridPosition};
use bevy::prelude::*;

pub fn sync_grid_to_transform(
    grid: Res<GridConfig>,
    mut movers: Query<(&GridPosition, &mut Transform), Changed<GridPosition>>,
) {
    for (cell, mut transform) in &mut movers {
        // Preserve the entity's render layer (z) — only x/y follow the grid.
        let z = transform.translation.z;
        transform.translation = grid.cell_to_world(cell.0, z);
    }
}
