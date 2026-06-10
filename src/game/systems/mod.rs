//! Gameplay systems, split by pipeline stage. See `game::TickSet` for how
//! they are ordered within a simulation tick.

pub mod collision;
pub mod consume;
pub mod input;
pub mod movement;
pub mod render_sync;
pub mod setup;
