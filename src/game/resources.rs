//! Gameplay resources shared across the game module.

use bevy::prelude::*;

/// The local player's score (= mass, rounded). Continuously synced from the
/// player worm while alive so the HUD and the game-over flow can read it.
#[derive(Resource, Debug, Default)]
pub struct Score(pub u32);

/// Allocates network-stable worm ids (authority only).
#[derive(Resource, Debug, Default)]
pub struct WormIdGen(u32);

impl WormIdGen {
    pub fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(1);
        self.0
    }
}

/// Per-tick record of deaths `(worm_id, controlling_client)`, drained by the
/// host's network broadcaster (cleared in solo/client).
#[derive(Resource, Debug, Default)]
pub struct DeathLedger(pub Vec<(u32, Option<u64>)>);
