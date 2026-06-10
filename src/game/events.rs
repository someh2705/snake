//! Gameplay messages and events — the deliberate Bevy 0.19 split, carried
//! over from the grid version of this project:
//!
//! - [`FoodEaten`] is a buffered **`Message`**: several independent systems
//!   (mass growth, the host's network broadcaster) each consume it from
//!   their own [`MessageReader`].
//! - [`WormDied`] is an observer **`Event`**: rare and interrupt-like, with
//!   one immediate reaction (convert the body to food, despawn, decide what
//!   the death means for this session).

use bevy::prelude::*;

/// A worm swallowed a pellet this tick.
#[derive(Message, Debug)]
pub struct FoodEaten {
    pub worm: Entity,
    pub value: f32,
}

/// A worm's head hit another worm (or the board filled in some other way).
#[derive(Event, Debug)]
pub struct WormDied {
    pub worm: Entity,
}
