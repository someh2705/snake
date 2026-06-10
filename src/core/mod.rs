//! Cross-cutting foundation shared by every screen: the state machine, the
//! camera, design tokens, world topology and the persisted leaderboard.

pub mod session;
pub mod states;
pub mod theme;
pub mod world;

use crate::persistence::Leaderboard;
use bevy::prelude::*;
use session::{PlayerName, SessionMode};
use states::{AppScreen, GamePhase};
use world::{GameRng, WorldConfig};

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
            .init_resource::<WorldConfig>()
            .init_resource::<GameRng>()
            .init_resource::<SessionMode>()
            .init_resource::<PlayerName>()
            // Disk IO happens exactly once, at startup, outside any system.
            // From here on the ECS only ever talks to the resource.
            .insert_resource(Leaderboard::load_or_default(LEADERBOARD_PATH))
            .add_systems(Startup, spawn_camera);
    }
}

/// One shared 2D camera renders both the arena and the UI. The game module
/// moves and zooms it while playing.
fn spawn_camera(mut commands: Commands) {
    commands.spawn((Name::new("Main camera"), Camera2d));
}
