//! Snake — a Bevy 0.19 study project with a BSN-first UI.
//!
//! The binary is nothing but composition: every feature lives in its own
//! plugin, and this file only decides which plugins make up the app.

mod core;
mod game;
mod persistence;
mod screens;
mod ui;

use bevy::prelude::*;
use bevy::window::WindowResolution;

fn main() -> AppExit {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Snake — Bevy 0.19 BSN".into(),
                // Fixed-size board game: a non-resizable window with a
                // forced 1.0 scale factor keeps the 17×17 board layout
                // identical on every display.
                resolution: WindowResolution::new(700, 760).with_scale_factor_override(1.0),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .add_plugins((
            crate::core::CorePlugin,
            ui::UiPlugin,
            screens::MenuPlugin,
            game::GamePlugin,
            screens::RankingPlugin,
        ))
        .run()
}
