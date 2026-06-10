//! Cross-cutting foundation shared by every screen: the state machine, the
//! camera, design tokens, grid math and the persisted leaderboard resource.

pub mod grid;
pub mod states;
pub mod theme;

use crate::persistence::Leaderboard;
use bevy::prelude::*;
use grid::GridConfig;
use states::{AppScreen, GamePhase};

/// Path of the leaderboard save file, relative to the working directory.
///
/// Kept deliberately simple for a learning project. A shipped game would
/// resolve a platform-specific data directory (e.g. via the `directories`
/// crate) instead of writing next to wherever the game was launched from.
const LEADERBOARD_PATH: &str = "leaderboard.ron";

pub struct CorePlugin;

impl Plugin for CorePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppScreen>()
            .add_sub_state::<GamePhase>()
            .insert_resource(ClearColor(theme::BACKGROUND))
            .init_resource::<GridConfig>()
            // Disk IO happens exactly once, at startup, outside any system.
            // From here on the ECS only ever talks to the resource.
            .insert_resource(Leaderboard::load_or_default(LEADERBOARD_PATH))
            .add_systems(Startup, spawn_camera);
    }
}

/// One shared 2D camera renders both the sprite world and the UI.
fn spawn_camera(mut commands: Commands) {
    commands.spawn((Name::new("Main camera"), Camera2d));
}
