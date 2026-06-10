//! Worm Arena — a Bevy 0.19 study project: slither-style gameplay, BSN UI,
//! and LAN multiplayer on engine-agnostic renet2.
//!
//! The binary is nothing but composition: every feature lives in its own
//! plugin, and this file only decides which plugins make up the app —
//! plus a few CLI flags so multiplayer can be tested headlessly:
//!
//! ```text
//! bsn.exe                    # menu
//! bsn.exe --host             # host a LAN game immediately
//! bsn.exe --join 127.0.0.1   # join a host immediately
//! bsn.exe --name Alice       # set the player name
//! ```

mod core;
mod game;
mod net;
mod persistence;
mod screens;
mod ui;

use crate::core::session::{DEFAULT_PORT, PlayerName, SessionMode};
use crate::core::states::AppScreen;
use bevy::prelude::*;
use bevy::window::WindowResolution;

fn main() -> AppExit {
    let cli = CliOptions::parse(std::env::args().skip(1));
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Worm Arena — Bevy 0.19 BSN".into(),
                resolution: WindowResolution::new(1100, 800).with_scale_factor_override(1.0),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(cli)
        .add_plugins((
            crate::core::CorePlugin,
            ui::UiPlugin,
            screens::MenuPlugin,
            game::GamePlugin,
            net::NetPlugin,
            screens::RankingPlugin,
        ))
        .add_systems(Startup, apply_cli_options)
        .run()
}

/// Command-line options (hand-parsed; not worth a dependency).
#[derive(Resource, Debug, Default)]
struct CliOptions {
    host: bool,
    join: Option<String>,
    name: Option<String>,
}

impl CliOptions {
    fn parse(mut args: impl Iterator<Item = String>) -> Self {
        let mut options = Self::default();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--host" => options.host = true,
                "--join" => options.join = args.next(),
                "--name" => options.name = args.next(),
                other => warn!("ignoring unknown argument {other:?}"),
            }
        }
        options
    }
}

/// Applies CLI flags: sets the player name and, for `--host`/`--join`,
/// skips the menu straight into the arena.
fn apply_cli_options(
    cli: Res<CliOptions>,
    mut player_name: ResMut<PlayerName>,
    mut mode: ResMut<SessionMode>,
    mut next_screen: ResMut<NextState<AppScreen>>,
) {
    if let Some(name) = &cli.name {
        player_name.0 = name.clone();
    }
    if cli.host {
        *mode = SessionMode::Host;
        next_screen.set(AppScreen::InGame);
    } else if let Some(join) = &cli.join {
        let text = if join.contains(':') {
            join.clone()
        } else {
            format!("{join}:{DEFAULT_PORT}")
        };
        match text.parse() {
            Ok(server_addr) => {
                *mode = SessionMode::Client { server_addr };
                next_screen.set(AppScreen::InGame);
            }
            Err(error) => error!("invalid --join address {join:?}: {error}"),
        }
    }
}
