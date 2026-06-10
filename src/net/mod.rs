//! LAN multiplayer on engine-agnostic `renet2`.
//!
//! Why not a `bevy_*` networking crate? Ecosystem wrappers are pinned to
//! specific Bevy versions, and none exist for a release candidate. The core
//! `renet2`/`renet2_netcode` crates have zero Bevy dependencies, so this thin
//! plugin does what `bevy_renet2` would: pump the transport every frame and
//! expose the connection as resources.
//!
//! Architecture: host-authoritative, snapshot-interpolated.
//!
//! ```text
//! Host (runs the full simulation)            Client (simulates nothing)
//! ──────────────────────────────             ───────────────────────────
//! remote inputs ──▶ TargetHeading            player input ──▶ Input @30Hz ──▶
//! sim tick 60Hz                              snapshots ──▶ buffer ──▶ lerp ──▶
//! snapshots @30Hz (heads only) ──▶           ghost heads ──▶ WormBody rebuilds
//! food/death events (reliable) ──▶           the body from the head's path
//! ```

pub mod client;
pub mod protocol;
pub mod server;

use crate::core::session::{is_client, is_host};
use crate::core::states::AppScreen;
use crate::game::SimSet;
use crate::game::food::FoodLedger;
use crate::game::resources::DeathLedger;
use bevy::prelude::*;
use client::NetClient;
use server::NetServer;

pub struct NetPlugin;

impl Plugin for NetPlugin {
    fn build(&self, app: &mut App) {
        app
            // -- host ---------------------------------------------------------
            .add_systems(
                OnEnter(AppScreen::InGame),
                server::start_server.run_if(is_host),
            )
            .add_systems(OnExit(AppScreen::InGame), server::stop_server)
            .add_systems(
                Update,
                (
                    server::update_server,
                    server::send_server_packets.after(server::update_server),
                )
                    .run_if(resource_exists::<NetServer>),
            )
            .add_systems(
                FixedUpdate,
                server::broadcast_state
                    .after(SimSet::Consume)
                    .run_if(resource_exists::<NetServer>),
            )
            // -- client -------------------------------------------------------
            .add_systems(
                OnEnter(AppScreen::InGame),
                client::start_client.run_if(is_client),
            )
            .add_systems(OnExit(AppScreen::InGame), client::stop_client)
            .add_systems(
                Update,
                (
                    client::update_client,
                    client::send_input.after(client::update_client),
                    client::send_client_packets.after(client::send_input),
                )
                    .run_if(resource_exists::<NetClient>),
            )
            .add_systems(
                FixedUpdate,
                client::drive_ghosts
                    .in_set(SimSet::Move)
                    .run_if(resource_exists::<NetClient>),
            )
            // -- solo ----------------------------------------------------------
            // Without a server draining them, the replication ledgers would
            // grow forever; in solo they're just cleared.
            .add_systems(
                Update,
                clear_ledgers.run_if(not(resource_exists::<NetServer>)),
            );
    }
}

fn clear_ledgers(mut food: ResMut<FoodLedger>, mut deaths: ResMut<DeathLedger>) {
    food.spawned.clear();
    food.eaten.clear();
    deaths.0.clear();
}
