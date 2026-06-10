//! Board, snake and food creation when a run starts, plus the shared segment
//! spawner reused by `grow_snake`.

use crate::core::grid::{GridConfig, GridPosition};
use crate::core::states::AppScreen;
use crate::core::theme;
use crate::game::components::{Food, SnakeHead, SnakeSegment};
use crate::game::resources::{DirectionQueue, LastTailPosition, Score, SnakeBody};
use crate::game::{BASE_TICK_HZ, INITIAL_SNAKE_LENGTH, Z_FOOD, Z_SNAKE};
use bevy::prelude::*;
use std::collections::VecDeque;

/// Visual breathing room between neighboring cell sprites, in world units.
const CELL_GAP: f32 = 2.0;

/// Returns every per-run resource to its starting value. Running this in
/// `OnEnter(AppScreen::InGame)` (before the spawn systems, via `chain`) makes
/// restarts trivially correct — there is no stale state to forget about.
pub fn reset_run(
    mut score: ResMut<Score>,
    mut body: ResMut<SnakeBody>,
    mut direction: ResMut<DirectionQueue>,
    mut last_tail: ResMut<LastTailPosition>,
    mut tick: ResMut<Time<Fixed>>,
) {
    *score = Score::default();
    body.0.clear();
    *direction = DirectionQueue::default();
    *last_tail = LastTailPosition::default();
    tick.set_timestep_hz(BASE_TICK_HZ);
}

/// Spawns the board backdrop sprite, centered on the world origin.
pub fn spawn_board(mut commands: Commands, grid: Res<GridConfig>) {
    commands.spawn((
        Name::new("Board"),
        Sprite::from_color(theme::BOARD, Vec2::splat(grid.board_size())),
        DespawnOnExit(AppScreen::InGame),
    ));
}

/// Spawns the initial snake: head in the center, body trailing left, ready
/// to move right (the `DirectionQueue` default).
pub fn spawn_snake(mut commands: Commands, grid: Res<GridConfig>, mut body: ResMut<SnakeBody>) {
    let head_cell = grid.center();
    body.0 = (0..INITIAL_SNAKE_LENGTH)
        .map(|i| {
            let cell = head_cell - IVec2::X * i;
            spawn_segment(&mut commands, &grid, cell, i == 0)
        })
        .collect::<VecDeque<_>>();
}

/// Spawns the food pellet at a deterministic starting cell a few squares
/// ahead of the snake. Later relocations are random (`relocate_food`), but a
/// fixed first cell makes every run open identically — friendlier for both
/// players and debugging.
pub fn spawn_food(mut commands: Commands, grid: Res<GridConfig>) {
    let cell = grid.center() + IVec2::X * 4;
    commands.spawn((
        Name::new("Food"),
        Food,
        GridPosition(cell),
        Sprite::from_color(theme::FOOD, Vec2::splat(grid.cell_size - CELL_GAP * 4.0)),
        Transform::from_translation(grid.cell_to_world(cell, Z_FOOD)),
        DespawnOnExit(AppScreen::InGame),
    ));
}

/// Spawns one snake segment at `cell` and returns its entity. Shared by the
/// initial spawn and by `grow_snake`.
pub fn spawn_segment(
    commands: &mut Commands,
    grid: &GridConfig,
    cell: IVec2,
    is_head: bool,
) -> Entity {
    let (name, color) = if is_head {
        ("Snake head", theme::SNAKE_HEAD)
    } else {
        ("Snake segment", theme::SNAKE_BODY)
    };
    let mut segment = commands.spawn((
        Name::new(name),
        SnakeSegment,
        GridPosition(cell),
        Sprite::from_color(color, Vec2::splat(grid.cell_size - CELL_GAP)),
        Transform::from_translation(grid.cell_to_world(cell, Z_SNAKE)),
        DespawnOnExit(AppScreen::InGame),
    ));
    if is_head {
        segment.insert(SnakeHead);
    }
    segment.id()
}
