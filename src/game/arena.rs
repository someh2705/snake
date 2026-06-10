//! Arena setup: background grid, the "dimension boundary" frame, initial
//! worms and the per-run resource reset.

use crate::core::session::{PlayerName, SessionMode};
use crate::core::states::AppScreen;
use crate::core::theme;
use crate::core::world::{GameRng, WorldConfig};
use crate::game::Z_BACKGROUND;
use crate::game::collision::ColliderCache;
use crate::game::components::AiControlled;
use crate::game::components::PlayerControlled;
use crate::game::food::{FoodIndex, FoodLedger};
use crate::game::resources::{DeathLedger, Score, WormIdGen};
use crate::game::worm::{START_MASS, VisualAssets, WormSpawnParams, spawn_worm};
use bevy::prelude::*;
use std::f32::consts::TAU;

const GRID_SPACING: f32 = 250.0;
const AI_WORMS: usize = 7;

/// Clears every per-run resource. Entities clean themselves up via
/// `DespawnOnExit(AppScreen::InGame)`.
pub fn reset_run(
    mut score: ResMut<Score>,
    mut colliders: ResMut<ColliderCache>,
    mut food_index: ResMut<FoodIndex>,
    mut food_ledger: ResMut<FoodLedger>,
    mut deaths: ResMut<DeathLedger>,
) {
    *score = Score::default();
    colliders.0.clear();
    food_index.0.clear();
    food_ledger.spawned.clear();
    food_ledger.eaten.clear();
    deaths.0.clear();
}

/// Background grid lines plus the glowing edge frame. Crossing the frame
/// teleports to the opposite side — the frame is there so players can see
/// where the "dimension" folds.
pub fn spawn_arena(mut commands: Commands, world: Res<WorldConfig>) {
    let size = world.size();
    let half = world.half_extent;
    let lines = (half / GRID_SPACING) as i32;
    for i in -lines..=lines {
        let offset = i as f32 * GRID_SPACING;
        commands.spawn((
            Sprite::from_color(theme::GRID_LINE, Vec2::new(2.0, size)),
            Transform::from_xyz(offset, 0.0, Z_BACKGROUND),
            DespawnOnExit(AppScreen::InGame),
        ));
        commands.spawn((
            Sprite::from_color(theme::GRID_LINE, Vec2::new(size, 2.0)),
            Transform::from_xyz(0.0, offset, Z_BACKGROUND),
            DespawnOnExit(AppScreen::InGame),
        ));
    }
    for (position, dimensions) in [
        (Vec2::new(0.0, half), Vec2::new(size + 12.0, 6.0)),
        (Vec2::new(0.0, -half), Vec2::new(size + 12.0, 6.0)),
        (Vec2::new(half, 0.0), Vec2::new(6.0, size + 12.0)),
        (Vec2::new(-half, 0.0), Vec2::new(6.0, size + 12.0)),
    ] {
        commands.spawn((
            Sprite::from_color(theme::WORLD_EDGE, dimensions),
            Transform::from_translation(position.extend(Z_BACKGROUND + 0.5)),
            DespawnOnExit(AppScreen::InGame),
        ));
    }
}

/// Spawns the player and the bot population (authority only — in client mode
/// worms arrive over the network instead).
pub fn spawn_initial_worms(
    mut commands: Commands,
    assets: Res<VisualAssets>,
    world: Res<WorldConfig>,
    mode: Res<SessionMode>,
    player_name: Res<PlayerName>,
    mut rng: ResMut<GameRng>,
    mut ids: ResMut<WormIdGen>,
) {
    if matches!(*mode, SessionMode::Client { .. }) {
        return;
    }
    let player = spawn_worm(
        &mut commands,
        &assets,
        WormSpawnParams {
            id: ids.next(),
            name: player_name.0.clone(),
            position: world.random_point(&mut rng) * 0.5,
            heading: rng.range_f32(0.0, TAU),
            mass: START_MASS,
        },
    );
    commands.entity(player).insert(PlayerControlled);

    const AI_NAMES: [&str; 8] = [
        "Wiggles", "Noodle", "Sprout", "Doodle", "Slinky", "Zigzag", "Curly", "Tangle",
    ];
    for index in 0..AI_WORMS {
        let id = ids.next();
        let bot = spawn_worm(
            &mut commands,
            &assets,
            WormSpawnParams {
                id,
                name: AI_NAMES[index % AI_NAMES.len()].to_owned(),
                position: world.random_point(&mut rng),
                heading: rng.range_f32(0.0, TAU),
                mass: START_MASS + rng.unit() * 30.0,
            },
        );
        commands.entity(bot).insert(AiControlled::default());
    }
}
