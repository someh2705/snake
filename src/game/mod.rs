//! The gameplay plugin — the architectural heart of the project.
//!
//! Simulation runs on a fixed tick (`FixedUpdate`, retuned at runtime as the
//! score grows) in three strictly ordered stages:
//!
//! ```text
//! TickSet::Move ──▶ TickSet::Collide ──▶ TickSet::Consume
//!  move_snake        check_collisions     grow_snake
//!                     │ trigger(GameOver)  update_score
//!                     │ write(FoodEaten)   relocate_food
//! ```
//!
//! Input sampling and rendering concerns stay in `Update`, decoupled from the
//! tick rate via the `DirectionQueue` resource and the `GridPosition` →
//! `Transform` sync.

pub mod components;
pub mod events;
pub mod resources;
pub mod systems;

mod game_over;
mod hud;

use crate::core::grid::GridRng;
use crate::core::states::{AppScreen, GamePhase};
use bevy::prelude::*;
use events::FoodEaten;
use resources::{DirectionQueue, LastTailPosition, Score, SnakeBody};
use systems::{collision, consume, input, movement, render_sync, setup};

// -- Game tuning ------------------------------------------------------------

/// Snake length at the start of a run (head included).
pub const INITIAL_SNAKE_LENGTH: i32 = 3;
/// Points awarded per food.
pub const POINTS_PER_FOOD: u32 = 10;
/// Simulation ticks per second at the start of a run.
pub const BASE_TICK_HZ: f64 = 8.0;
/// Tick-rate gain per point — each food makes the snake slightly faster.
pub const HZ_PER_POINT: f64 = 0.05;
/// Speed cap so late game stays humanly playable.
pub const MAX_TICK_HZ: f64 = 16.0;

// -- Render layers (sprite z) ------------------------------------------------

pub const Z_FOOD: f32 = 1.0;
pub const Z_SNAKE: f32 = 2.0;

/// Stages of one simulation tick, executed in declaration order.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TickSet {
    Move,
    Collide,
    Consume,
}

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app
            // Fan-out message: one writer (collision), three readers (consume).
            .add_message::<FoodEaten>()
            // Interrupt-style event: immediate, exactly-once reaction.
            .add_observer(game_over::on_game_over)
            .insert_resource(Time::<Fixed>::from_hz(BASE_TICK_HZ))
            .init_resource::<SnakeBody>()
            .init_resource::<Score>()
            .init_resource::<DirectionQueue>()
            .init_resource::<LastTailPosition>()
            .init_resource::<GridRng>()
            .init_resource::<game_over::NameEntry>()
            // The whole tick pipeline only advances while actually playing.
            .configure_sets(
                FixedUpdate,
                (TickSet::Move, TickSet::Collide, TickSet::Consume)
                    .chain()
                    .run_if(in_state(GamePhase::Running)),
            )
            .add_systems(
                OnEnter(AppScreen::InGame),
                (
                    setup::reset_run,
                    setup::spawn_board,
                    setup::spawn_snake,
                    setup::spawn_food,
                    hud::spawn_hud,
                )
                    .chain(),
            )
            .add_systems(
                FixedUpdate,
                (
                    movement::move_snake.in_set(TickSet::Move),
                    collision::check_collisions.in_set(TickSet::Collide),
                    (
                        consume::grow_snake,
                        consume::update_score,
                        consume::relocate_food,
                    )
                        .in_set(TickSet::Consume),
                ),
            )
            .add_systems(
                Update,
                (
                    input::queue_direction_input.run_if(in_state(GamePhase::Running)),
                    render_sync::sync_grid_to_transform.run_if(in_state(AppScreen::InGame)),
                    hud::update_score_text
                        .run_if(in_state(AppScreen::InGame).and_then(resource_changed::<Score>)),
                ),
            )
            .add_systems(OnEnter(GamePhase::GameOver), game_over::enter_game_over)
            .add_systems(
                Update,
                (
                    game_over::read_name_input,
                    game_over::sync_name_display.run_if(resource_changed::<game_over::NameEntry>),
                )
                    .chain()
                    .run_if(in_state(GamePhase::GameOver)),
            );
    }
}
