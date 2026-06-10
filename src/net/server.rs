//! Host side: an authoritative renet2 server living inside the game process.
//!
//! The host runs the exact same simulation as solo play; these systems only
//! (a) feed remote players' steering into their worms and (b) replicate what
//! happened — snapshots of worm heads plus reliable food/death events drained
//! from the gameplay ledgers.

use crate::core::session::{DEFAULT_PORT, SessionMode};
use crate::core::world::{GameRng, WorldConfig};
use crate::game::components::*;
use crate::game::food::{FoodIndex, FoodLedger};
use crate::game::resources::{DeathLedger, WormIdGen};
use crate::game::worm::{START_MASS, VisualAssets, WormSpawnParams, spawn_worm};
use crate::net::protocol::*;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use renet2::{ConnectionConfig, DefaultChannel, RenetServer, ServerEvent};
use renet2_netcode::{
    NativeSocket, NetcodeServerTransport, ServerAuthentication, ServerSetupConfig,
};
use std::f32::consts::TAU;
use std::net::UdpSocket;
use std::time::SystemTime;

const MAX_CLIENTS: usize = 8;

#[derive(Resource)]
pub struct NetServer {
    pub server: RenetServer,
    pub transport: NetcodeServerTransport,
}

/// client id → that player's worm entity.
#[derive(Resource, Debug, Default)]
pub struct ClientRegistry(pub HashMap<u64, Entity>);

/// Binds the UDP socket and stands up the server. On failure the run
/// degrades to solo play instead of crashing.
pub fn start_server(mut commands: Commands, mut mode: ResMut<SessionMode>) {
    let result = (|| -> Result<NetServer, std::io::Error> {
        let socket = UdpSocket::bind(("0.0.0.0", DEFAULT_PORT))?;
        let public_addr = format!("127.0.0.1:{DEFAULT_PORT}").parse().unwrap();
        let config = ServerSetupConfig {
            current_time: SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default(),
            max_clients: MAX_CLIENTS,
            protocol_id: PROTOCOL_ID,
            socket_addresses: vec![vec![public_addr]],
            authentication: ServerAuthentication::Unsecure,
        };
        let socket = NativeSocket::new(socket).map_err(std::io::Error::other)?;
        let transport = NetcodeServerTransport::new(config, socket)?;
        Ok(NetServer {
            server: RenetServer::new(ConnectionConfig::from_shared_channels(
                DefaultChannel::config(),
            )),
            transport,
        })
    })();

    match result {
        Ok(net) => {
            info!("hosting on UDP port {DEFAULT_PORT}");
            commands.insert_resource(net);
            commands.init_resource::<ClientRegistry>();
        }
        Err(error) => {
            error!("could not start server ({error}); falling back to solo");
            *mode = SessionMode::Solo;
        }
    }
}

pub fn stop_server(mut commands: Commands, net: Option<ResMut<NetServer>>) {
    if let Some(mut net) = net {
        let NetServer { server, transport } = &mut *net;
        transport.disconnect_all(server);
        commands.remove_resource::<NetServer>();
        commands.remove_resource::<ClientRegistry>();
    }
}

/// Pumps the transport, admits new players, and applies remote steering.
#[expect(
    clippy::too_many_arguments,
    reason = "systems declare their data dependencies as parameters"
)]
pub fn update_server(
    time: Res<Time>,
    mut commands: Commands,
    mut net: ResMut<NetServer>,
    mut registry: ResMut<ClientRegistry>,
    assets: Res<VisualAssets>,
    world: Res<WorldConfig>,
    mut rng: ResMut<GameRng>,
    mut worm_ids: ResMut<WormIdGen>,
    mut worms: Query<(
        &WormId,
        &mut WormName,
        &Transform,
        &WormMass,
        &Heading,
        &mut TargetHeading,
        &mut Boosting,
    )>,
    mut labels: Query<(&LabelOf, &mut Text2d)>,
    food: Query<(&Food, &Transform), Without<WormId>>,
    food_index: Res<FoodIndex>,
) {
    let NetServer { server, transport } = &mut *net;
    server.update(time.delta());
    if let Err(errors) = transport.update(time.delta(), server) {
        for error in errors {
            warn!("server transport: {error}");
        }
    }

    while let Some(event) = server.get_event() {
        match event {
            ServerEvent::ClientConnected { client_id } => {
                let id = worm_ids.next();
                let name = format!("Player-{}", id);
                let position = world.random_point(&mut rng) * 0.7;
                let heading = rng.range_f32(0.0, TAU);
                let worm = spawn_worm(
                    &mut commands,
                    &assets,
                    WormSpawnParams {
                        id,
                        name: name.clone(),
                        position,
                        heading,
                        mass: START_MASS,
                    },
                );
                commands
                    .entity(worm)
                    .insert(NetControlled { client: client_id });
                registry.0.insert(client_id, worm);
                info!("client {client_id} connected as worm {id}");

                // Existing worms + pellets, plus the newcomer (its spawn
                // command hasn't been applied yet, so append manually).
                let mut inits: Vec<WormInit> = worms
                    .iter()
                    .map(|(id, name, transform, mass, heading, ..)| WormInit {
                        id: id.0,
                        name: name.0.clone(),
                        pos: transform.translation.truncate().into(),
                        heading: heading.0,
                        mass: mass.0,
                    })
                    .collect();
                inits.push(WormInit {
                    id,
                    name: name.clone(),
                    pos: position.into(),
                    heading,
                    mass: START_MASS,
                });
                let pellets: Vec<FoodInit> = food
                    .iter()
                    .filter(|(pellet, _)| food_index.0.contains_key(&pellet.id))
                    .map(|(pellet, transform)| FoodInit {
                        id: pellet.id,
                        pos: transform.translation.truncate().into(),
                        value: pellet.value,
                    })
                    .collect();
                server.send_message(
                    client_id,
                    DefaultChannel::ReliableOrdered,
                    encode(&ServerToClient::Welcome {
                        your_worm: id,
                        worms: inits,
                        food: pellets,
                    }),
                );
                server.broadcast_message_except(
                    client_id,
                    DefaultChannel::ReliableOrdered,
                    encode(&ServerToClient::WormSpawned(WormInit {
                        id,
                        name,
                        pos: position.into(),
                        heading,
                        mass: START_MASS,
                    })),
                );
            }
            ServerEvent::ClientDisconnected { client_id, reason } => {
                info!("client {client_id} disconnected: {reason}");
                if let Some(worm) = registry.0.remove(&client_id) {
                    // Treat a disconnect as a death: corpse becomes food and
                    // the DeathLedger broadcast informs the other clients.
                    commands.trigger(crate::game::events::WormDied { worm });
                }
            }
        }
    }

    // Apply remote steering and hellos.
    for client_id in server.clients_id() {
        while let Some(bytes) = server.receive_message(client_id, DefaultChannel::Unreliable) {
            let Some(ClientToServer::Input {
                target_heading,
                boost,
            }) = decode(&bytes)
            else {
                continue;
            };
            if let Some(&worm) = registry.0.get(&client_id)
                && let Ok((.., mut target, mut boosting)) = worms.get_mut(worm)
            {
                target.0 = target_heading;
                boosting.0 = boost;
            }
        }
        while let Some(bytes) = server.receive_message(client_id, DefaultChannel::ReliableOrdered) {
            let Some(ClientToServer::Hello { name }) = decode::<ClientToServer>(&bytes) else {
                continue;
            };
            let name: String = name.chars().take(16).collect();
            let Some(&worm) = registry.0.get(&client_id) else {
                continue;
            };
            let Ok((worm_id, mut worm_name, ..)) = worms.get_mut(worm) else {
                continue;
            };
            let worm_id = worm_id.0;
            worm_name.0 = name.clone();
            for (label_of, mut text) in &mut labels {
                if label_of.0 == worm {
                    text.0 = name.clone();
                }
            }
            server.broadcast_message(
                DefaultChannel::ReliableOrdered,
                encode(&ServerToClient::WormRenamed { id: worm_id, name }),
            );
        }
    }
}

/// Replicates the tick's outcome: food/death events every tick, head
/// snapshots every [`SNAPSHOT_EVERY_N_TICKS`].
pub fn broadcast_state(
    mut net: ResMut<NetServer>,
    mut food_ledger: ResMut<FoodLedger>,
    mut deaths: ResMut<DeathLedger>,
    worms: Query<(&WormId, &Transform, &Heading, &WormMass), With<WormBody>>,
    mut tick: Local<u32>,
) {
    let server = &mut net.server;

    if !food_ledger.spawned.is_empty() {
        let pellets = food_ledger
            .spawned
            .drain(..)
            .map(|(id, pos, value)| FoodInit {
                id,
                pos: pos.into(),
                value,
            })
            .collect();
        server.broadcast_message(
            DefaultChannel::ReliableOrdered,
            encode(&ServerToClient::FoodSpawned(pellets)),
        );
    }
    if !food_ledger.eaten.is_empty() {
        let eaten = food_ledger.eaten.drain(..).collect();
        server.broadcast_message(
            DefaultChannel::ReliableOrdered,
            encode(&ServerToClient::FoodEaten(eaten)),
        );
    }
    for (worm_id, _client) in deaths.0.drain(..) {
        server.broadcast_message(
            DefaultChannel::ReliableOrdered,
            encode(&ServerToClient::WormDied { id: worm_id }),
        );
    }

    *tick = tick.wrapping_add(1);
    if tick.is_multiple_of(SNAPSHOT_EVERY_N_TICKS) {
        let snaps: Vec<WormSnap> = worms
            .iter()
            .map(|(id, transform, heading, mass)| WormSnap {
                id: id.0,
                pos: transform.translation.truncate().into(),
                heading: heading.0,
                mass: mass.0,
            })
            .collect();
        server.broadcast_message(
            DefaultChannel::Unreliable,
            encode(&ServerToClient::Snapshot { worms: snaps }),
        );
    }
}

pub fn send_server_packets(mut net: ResMut<NetServer>) {
    let NetServer { server, transport } = &mut *net;
    transport.send_packets(server);
}
