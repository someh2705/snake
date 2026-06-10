//! Session mode: who simulates the world this run.
//!
//! - `Solo` and `Host` run the authoritative simulation locally (host also
//!   replicates it to clients).
//! - `Client` runs no simulation at all: every worm — including the player's
//!   own — is a "ghost" driven by interpolated server snapshots.

use bevy::prelude::*;
use std::net::SocketAddr;

/// UDP port the host listens on.
pub const DEFAULT_PORT: u16 = 5111;

#[derive(Resource, Debug, Clone, PartialEq, Eq, Default)]
pub enum SessionMode {
    #[default]
    Solo,
    Host,
    Client {
        server_addr: SocketAddr,
    },
}

/// Run condition: true when this instance owns the simulation.
pub fn is_authority(mode: Res<SessionMode>) -> bool {
    !matches!(*mode, SessionMode::Client { .. })
}

/// Run condition: true when this instance hosts for remote clients.
pub fn is_host(mode: Res<SessionMode>) -> bool {
    matches!(*mode, SessionMode::Host)
}

/// Run condition: true when this instance is a remote client.
pub fn is_client(mode: Res<SessionMode>) -> bool {
    matches!(*mode, SessionMode::Client { .. })
}

/// The local player's display name (CLI `--name`, defaults to "Player").
#[derive(Resource, Debug, Clone)]
pub struct PlayerName(pub String);

impl Default for PlayerName {
    fn default() -> Self {
        Self("Player".to_owned())
    }
}
