//! Consumers of the [`FoodEaten`] message. Each system has its own
//! [`MessageReader`] cursor — the same message fans out to all three without
//! any coupling between them. They all live in `TickSet::Consume`, after
//! collision detection.

use crate::core::grid::{GridConfig, GridPosition, GridRng};
use crate::game::components::{Food, SnakeSegment};
use crate::game::events::{FoodEaten, GameOver, GameOverCause};
use crate::game::resources::{LastTailPosition, Score, SnakeBody};
use crate::game::systems::setup::spawn_segment;
use crate::game::{BASE_TICK_HZ, HZ_PER_POINT, MAX_TICK_HZ, POINTS_PER_FOOD};
use bevy::prelude::*;

/// Extends the body by one segment at the cell the tail just vacated.
pub fn grow_snake(
    mut eaten: MessageReader<FoodEaten>,
    mut commands: Commands,
    grid: Res<GridConfig>,
    mut body: ResMut<SnakeBody>,
    last_tail: Res<LastTailPosition>,
) {
    for _ in eaten.read() {
        let Some(cell) = last_tail.0 else {
            continue;
        };
        let segment = spawn_segment(&mut commands, &grid, cell, false);
        body.0.push_back(segment);
    }
}

/// Awards points and gently accelerates the simulation — the classic Snake
/// difficulty curve, implemented by retuning `Time<Fixed>` at runtime.
pub fn update_score(
    mut eaten: MessageReader<FoodEaten>,
    mut score: ResMut<Score>,
    mut tick: ResMut<Time<Fixed>>,
) {
    for _ in eaten.read() {
        score.0 += POINTS_PER_FOOD;
        let hz = (BASE_TICK_HZ + f64::from(score.0) * HZ_PER_POINT).min(MAX_TICK_HZ);
        tick.set_timestep_hz(hz);
    }
}

/// Moves the (single) food entity to a random free cell. If no free cell is
/// left the snake has filled the board, which ends the run as a victory.
#[expect(
    clippy::too_many_arguments,
    reason = "systems declare their data dependencies as parameters; \
              grouping these would only obscure what this stage touches"
)]
pub fn relocate_food(
    mut eaten: MessageReader<FoodEaten>,
    grid: Res<GridConfig>,
    mut rng: ResMut<GridRng>,
    mut food: Single<&mut GridPosition, With<Food>>,
    segments: Query<&GridPosition, (With<SnakeSegment>, Without<Food>)>,
    last_tail: Res<LastTailPosition>,
    score: Res<Score>,
    mut commands: Commands,
) {
    for _ in eaten.read() {
        // The segment spawned by `grow_snake` this tick is still a queued
        // command, so its cell must be excluded explicitly via `last_tail`.
        let occupied: Vec<IVec2> = segments
            .iter()
            .map(|position| position.0)
            .chain(last_tail.0)
            .collect();
        let free: Vec<IVec2> = grid
            .iter_cells()
            .filter(|cell| !occupied.contains(cell))
            .collect();

        if free.is_empty() {
            commands.trigger(GameOver {
                cause: GameOverCause::BoardFilled,
                score: score.0,
            });
            return;
        }
        food.0 = free[rng.index(free.len())];
    }
}
