//! Wire protocol: serde types encoded with postcard.
//!
//! Design notes:
//! - Reliable-ordered channel carries *events* (joins, deaths, food changes).
//! - Unreliable channel carries the high-rate streams (inputs, snapshots) —
//!   a lost snapshot is obsolete by the time it could be resent.
//! - Snapshots contain only worm *heads*. Each client rebuilds full bodies
//!   locally by feeding the interpolated head stream into the same
//!   [`WormBody`](crate::game::components::WormBody) path model the server
//!   uses — hundreds of segments replicated for ~20 bytes per worm.

use serde::{Deserialize, Serialize};

/// Shared protocol magic; bump when the wire format changes.
pub const PROTOCOL_ID: u64 = 0xB54E_2026_0019;

/// Snapshots are sent every other 60 Hz simulation tick (30 Hz).
pub const SNAPSHOT_EVERY_N_TICKS: u32 = 2;
/// Client input send rate.
pub const INPUT_HZ: f32 = 30.0;
/// Clients render this far in the past so there is always a pair of
/// snapshots to interpolate between (~2 snapshot intervals + margin).
pub const INTERP_DELAY: f32 = 0.1;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ClientToServer {
    /// Sent once after connecting.
    Hello { name: String },
    /// Steering intent, sent at [`INPUT_HZ`] on the unreliable channel.
    Input { target_heading: f32, boost: bool },
}

/// Everything needed to materialize a worm replica.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WormInit {
    pub id: u32,
    pub name: String,
    pub pos: [f32; 2],
    pub heading: f32,
    pub mass: f32,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct FoodInit {
    pub id: u32,
    pub pos: [f32; 2],
    pub value: f32,
}

/// One worm's head in a snapshot — the body is derived client-side.
#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct WormSnap {
    pub id: u32,
    pub pos: [f32; 2],
    pub heading: f32,
    pub mass: f32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ServerToClient {
    /// First reliable message after connecting: the full world.
    Welcome {
        your_worm: u32,
        worms: Vec<WormInit>,
        food: Vec<FoodInit>,
    },
    WormSpawned(WormInit),
    WormRenamed {
        id: u32,
        name: String,
    },
    WormDied {
        id: u32,
    },
    FoodSpawned(Vec<FoodInit>),
    FoodEaten(Vec<u32>),
    /// Unreliable, 30 Hz.
    Snapshot {
        worms: Vec<WormSnap>,
    },
}

pub fn encode<T: Serialize>(value: &T) -> Vec<u8> {
    postcard::to_allocvec(value).unwrap_or_else(|error| {
        error!("failed to encode network message: {error}");
        Vec::new()
    })
}

pub fn decode<T: for<'de> Deserialize<'de>>(bytes: &[u8]) -> Option<T> {
    match postcard::from_bytes(bytes) {
        Ok(value) => Some(value),
        Err(error) => {
            warn!("dropping undecodable network message: {error}");
            None
        }
    }
}

use bevy::prelude::{error, warn};
