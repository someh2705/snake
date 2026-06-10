//! Gameplay messages and events — and a deliberate demonstration of when to
//! use which in Bevy 0.19:
//!
//! - [`FoodEaten`] is a buffered **`Message`**: it fans out to several
//!   independent consumers (`grow_snake`, `update_score`, `relocate_food`)
//!   that each pull it from their own [`MessageReader`] on their own
//!   schedule. Buffered messages are the right tool for one-producer /
//!   many-consumer streams.
//! - [`GameOver`] is an observer **`Event`**: a rare, interrupt-like
//!   occurrence where exactly one immediate reaction matters. Triggering it
//!   runs the observer right at the next command flush — no polling system
//!   needed.

use bevy::prelude::*;

/// The snake's head landed on the food this tick.
#[derive(Message, Debug)]
pub struct FoodEaten;

/// The run just ended.
#[derive(Event, Debug)]
pub struct GameOver {
    pub cause: GameOverCause,
    pub score: u32,
}

#[derive(Debug, Clone, Copy)]
pub enum GameOverCause {
    HitWall,
    HitSelf,
    /// The snake filled the entire board — the closest thing Snake has to
    /// a victory.
    BoardFilled,
}
