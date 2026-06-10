//! Application-level state machine.
//!
//! Two layers of state drive the whole app:
//!
//! - [`AppScreen`] is the top-level screen (menu / game / ranking). Every
//!   screen plugin hangs its setup, teardown and run conditions off this.
//! - [`GamePhase`] is a [`SubStates`] that only exists while
//!   `AppScreen::InGame` is active. Modelling "game over" as a sub-state keeps
//!   the dead snake visible behind the overlay (we never leave `InGame` until
//!   the player submits or skips) and gives us two independent cleanup scopes:
//!   `DespawnOnExit(AppScreen::InGame)` for gameplay entities and
//!   `DespawnOnExit(GamePhase::GameOver)` for the overlay.

use bevy::prelude::*;

/// Top-level screens of the application.
#[derive(States, Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum AppScreen {
    #[default]
    Menu,
    InGame,
    Ranking,
}

/// Phase of a running game. Only exists while [`AppScreen::InGame`] is active;
/// Bevy creates and destroys the `State<GamePhase>` resource automatically.
#[derive(SubStates, Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[source(AppScreen = AppScreen::InGame)]
pub enum GamePhase {
    #[default]
    Running,
    GameOver,
}
