//! The gameplay plugin — a slither-style worm arena.
//!
//! Simulation runs on a 60 Hz fixed tick in five strictly ordered stages:
//!
//! ```text
//! SimSet::Steer ─▶ SimSet::Move ─▶ SimSet::Body ─▶ SimSet::Collide ─▶ SimSet::Consume
//!  ai_steer        move_worms      update_bodies   rebuild_cache       attract/eat food
//!  (net: inputs)   (net: ghosts)   head visuals    check_collisions    boost drain
//!                                                   │ trigger(WormDied) maintain food
//! ```
//!
//! Who simulates depends on [`SessionMode`]: Solo and Host run everything;
//! a Client runs only `Move` (snapshot-driven ghosts) and `Body` — the rest
//! arrives over the network.

pub mod ai;
pub mod arena;
pub mod camera;
pub mod collision;
pub mod components;
pub mod death;
pub mod events;
pub mod food;
pub mod input;
pub mod movement;
pub mod resources;
pub mod worm;

mod game_over;
mod hud;

use crate::core::session::{is_authority, is_host};
use crate::core::states::{AppScreen, GamePhase};
use bevy::prelude::*;
use events::FoodEaten;

// -- Render layers (z) --------------------------------------------------------

pub const Z_BACKGROUND: f32 = -10.0;
pub const Z_FOOD: f32 = 0.0;
pub const Z_SEGMENT: f32 = 1.0;
pub const Z_HEAD: f32 = 2.0;
pub const Z_LABEL: f32 = 6.0;

/// Simulation ticks per second.
const TICK_HZ: f64 = 60.0;

/// Stages of one simulation tick, executed in declaration order.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SimSet {
    Steer,
    Move,
    Body,
    Collide,
    Consume,
}

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        // The world keeps simulating while the host's own worm is dead —
        // remote players are still playing on this instance's authority.
        let sim_active = in_state(GamePhase::Running).or_else(is_host);

        app.add_message::<FoodEaten>()
            .add_observer(death::on_worm_died)
            .insert_resource(Time::<Fixed>::from_hz(TICK_HZ))
            .init_resource::<resources::Score>()
            .init_resource::<resources::WormIdGen>()
            .init_resource::<resources::DeathLedger>()
            .init_resource::<collision::ColliderCache>()
            .init_resource::<food::FoodIdGen>()
            .init_resource::<food::FoodIndex>()
            .init_resource::<food::FoodLedger>()
            .init_resource::<game_over::NameEntry>()
            .add_systems(Startup, worm::build_visual_assets)
            .configure_sets(
                FixedUpdate,
                (
                    SimSet::Steer,
                    SimSet::Move,
                    SimSet::Body,
                    SimSet::Collide,
                    SimSet::Consume,
                )
                    .chain()
                    .run_if(in_state(AppScreen::InGame)),
            )
            .add_systems(
                FixedUpdate,
                (
                    ai::ai_steer
                        .in_set(SimSet::Steer)
                        .run_if(is_authority.and_then(sim_active.clone())),
                    movement::move_worms
                        .in_set(SimSet::Move)
                        .run_if(is_authority.and_then(sim_active.clone())),
                    (worm::sync_head_visuals, worm::update_bodies)
                        .chain()
                        .in_set(SimSet::Body),
                    (
                        collision::rebuild_collider_cache,
                        collision::check_collisions,
                    )
                        .chain()
                        .in_set(SimSet::Collide)
                        .run_if(is_authority.and_then(sim_active.clone())),
                    (
                        food::attract_and_eat_food,
                        food::apply_food_mass,
                        food::boost_drain,
                        food::maintain_food,
                    )
                        .in_set(SimSet::Consume)
                        .run_if(is_authority.and_then(sim_active)),
                ),
            )
            .add_systems(
                OnEnter(AppScreen::InGame),
                (
                    arena::reset_run,
                    arena::spawn_arena,
                    arena::spawn_initial_worms,
                    hud::spawn_hud,
                )
                    .chain(),
            )
            .add_systems(OnExit(AppScreen::InGame), camera::reset_camera)
            .add_systems(
                Update,
                (
                    input::player_steering.run_if(in_state(GamePhase::Running)),
                    death::respawn_ai.run_if(in_state(AppScreen::InGame).and_then(is_authority)),
                    camera::camera_follow.run_if(in_state(AppScreen::InGame)),
                    worm::follow_labels.run_if(in_state(AppScreen::InGame)),
                    hud::sync_score.run_if(in_state(AppScreen::InGame)),
                    hud::update_score_text.run_if(
                        in_state(AppScreen::InGame).and_then(resource_changed::<resources::Score>),
                    ),
                    hud::update_worm_count.run_if(in_state(AppScreen::InGame)),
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
