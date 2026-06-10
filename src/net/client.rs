//! Client side: connect, replicate, interpolate.
//!
//! Every worm on a client — including the player's own — is a [`Ghost`]:
//! its head follows the interpolated 30 Hz snapshot stream, and its body is
//! rebuilt locally by feeding that head into the same [`WormBody`] path
//! model the server simulates with. No prediction: on a LAN the ~100 ms
//! interpolation delay is imperceptible for this kind of game.

use crate::core::session::{PlayerName, SessionMode};
use crate::core::states::AppScreen;
use crate::core::world::WorldConfig;
use crate::game::components::*;
use crate::game::events::WormDied;
use crate::game::food::{FoodIndex, spawn_food_entity};
use crate::game::worm::{
    VisualAssets, WormSpawnParams, length_for_mass, radius_for_mass, shortest_angle_diff,
    spacing_for_radius, spawn_worm,
};
use crate::net::protocol::*;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use renet2::{ConnectionConfig, DefaultChannel, RenetClient};
use renet2_netcode::{ClientAuthentication, NativeSocket, NetcodeClientTransport};
use std::collections::VecDeque;
use std::net::UdpSocket;
use std::time::SystemTime;

#[derive(Resource)]
pub struct NetClient {
    pub client: RenetClient,
    pub transport: NetcodeClientTransport,
    pub said_hello: bool,
}

/// Server worm id → local replica entity, plus which one is ours.
#[derive(Resource, Debug, Default)]
pub struct ReplicaIndex {
    pub worms: HashMap<u32, Entity>,
    pub my_worm: Option<u32>,
}

#[derive(Debug)]
pub struct SnapshotFrame {
    /// Local receive time (`Time::elapsed_secs`) — interpolation runs on the
    /// receive-time axis, which absorbs clock differences automatically.
    pub at: f32,
    pub worms: Vec<WormSnap>,
}

#[derive(Resource, Debug, Default)]
pub struct SnapshotBuffer(pub VecDeque<SnapshotFrame>);

/// Opens the UDP socket and starts connecting. Failure sends the player
/// back to the menu instead of crashing.
pub fn start_client(
    mut commands: Commands,
    mode: Res<SessionMode>,
    mut next_screen: ResMut<NextState<AppScreen>>,
) {
    let SessionMode::Client { server_addr } = *mode else {
        return;
    };
    let result = (|| -> Result<NetClient, std::io::Error> {
        let socket = UdpSocket::bind("0.0.0.0:0")?;
        let current_time = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default();
        let authentication = ClientAuthentication::Unsecure {
            protocol_id: PROTOCOL_ID,
            client_id: current_time.as_nanos() as u64,
            socket_id: 0,
            server_addr,
            user_data: None,
        };
        let socket = NativeSocket::new(socket).map_err(std::io::Error::other)?;
        let transport = NetcodeClientTransport::new(current_time, authentication, socket)
            .map_err(std::io::Error::other)?;
        Ok(NetClient {
            client: RenetClient::new(
                ConnectionConfig::from_shared_channels(DefaultChannel::config()),
                false,
            ),
            transport,
            said_hello: false,
        })
    })();

    match result {
        Ok(net) => {
            info!("connecting to {server_addr} ...");
            commands.insert_resource(net);
            commands.init_resource::<ReplicaIndex>();
            commands.init_resource::<SnapshotBuffer>();
        }
        Err(error) => {
            error!("could not start client ({error}); returning to menu");
            next_screen.set(AppScreen::Menu);
        }
    }
}

pub fn stop_client(mut commands: Commands, net: Option<ResMut<NetClient>>) {
    if let Some(mut net) = net {
        net.transport.disconnect();
        commands.remove_resource::<NetClient>();
        commands.remove_resource::<ReplicaIndex>();
        commands.remove_resource::<SnapshotBuffer>();
    }
}

/// Pumps the transport and applies every server message.
#[expect(
    clippy::too_many_arguments,
    reason = "systems declare their data dependencies as parameters"
)]
pub fn update_client(
    time: Res<Time>,
    mut commands: Commands,
    mut net: ResMut<NetClient>,
    mut replicas: ResMut<ReplicaIndex>,
    mut snapshots: ResMut<SnapshotBuffer>,
    mut food_index: ResMut<FoodIndex>,
    assets: Res<VisualAssets>,
    player_name: Res<PlayerName>,
    mut next_screen: ResMut<NextState<AppScreen>>,
    mut names: Query<&mut WormName>,
    mut labels: Query<(&LabelOf, &mut Text2d)>,
) {
    let NetClient {
        client,
        transport,
        said_hello,
    } = &mut *net;
    client.update(time.delta());
    if let Err(error) = transport.update(time.delta(), client) {
        warn!("client transport: {error}");
    }
    if client.is_disconnected() {
        error!("lost connection to server; returning to menu");
        next_screen.set(AppScreen::Menu);
        return;
    }
    if client.is_connected() && !*said_hello {
        *said_hello = true;
        client.send_message(
            DefaultChannel::ReliableOrdered,
            encode(&ClientToServer::Hello {
                name: player_name.0.clone(),
            }),
        );
    }

    let spawn_replica = |commands: &mut Commands,
                         replicas: &mut ReplicaIndex,
                         init: WormInit,
                         assets: &VisualAssets| {
        let entity = spawn_worm(
            commands,
            assets,
            WormSpawnParams {
                id: init.id,
                name: init.name,
                position: init.pos.into(),
                heading: init.heading,
                mass: init.mass,
            },
        );
        commands.entity(entity).insert(Ghost);
        if replicas.my_worm == Some(init.id) {
            commands.entity(entity).insert(PlayerControlled);
        }
        replicas.worms.insert(init.id, entity);
    };

    while let Some(bytes) = client.receive_message(DefaultChannel::ReliableOrdered) {
        let Some(message) = decode::<ServerToClient>(&bytes) else {
            continue;
        };
        match message {
            ServerToClient::Welcome {
                your_worm,
                worms,
                food,
            } => {
                info!("welcome: we are worm {your_worm}");
                replicas.my_worm = Some(your_worm);
                for init in worms {
                    spawn_replica(&mut commands, &mut replicas, init, &assets);
                }
                for pellet in food {
                    spawn_food_entity(
                        &mut commands,
                        &assets,
                        &mut food_index,
                        pellet.id,
                        pellet.pos.into(),
                        pellet.value,
                    );
                }
            }
            ServerToClient::WormSpawned(init) => {
                spawn_replica(&mut commands, &mut replicas, init, &assets);
            }
            ServerToClient::WormRenamed { id, name } => {
                if let Some(&worm) = replicas.worms.get(&id) {
                    if let Ok(mut worm_name) = names.get_mut(worm) {
                        worm_name.0 = name.clone();
                    }
                    for (label_of, mut text) in &mut labels {
                        if label_of.0 == worm {
                            text.0 = name.clone();
                        }
                    }
                }
            }
            ServerToClient::WormDied { id } => {
                if let Some(worm) = replicas.worms.remove(&id) {
                    // Reuse the death observer: on a client it skips the
                    // food conversion (not authority) but still despawns the
                    // replica and — if it was ours — ends the run.
                    commands.trigger(WormDied { worm });
                }
            }
            ServerToClient::FoodSpawned(pellets) => {
                for pellet in pellets {
                    spawn_food_entity(
                        &mut commands,
                        &assets,
                        &mut food_index,
                        pellet.id,
                        pellet.pos.into(),
                        pellet.value,
                    );
                }
            }
            ServerToClient::FoodEaten(ids) => {
                for id in ids {
                    if let Some(entity) = food_index.0.remove(&id) {
                        commands.entity(entity).despawn();
                    }
                }
            }
            ServerToClient::Snapshot { .. } => {}
        }
    }

    while let Some(bytes) = client.receive_message(DefaultChannel::Unreliable) {
        if let Some(ServerToClient::Snapshot { worms }) = decode(&bytes) {
            snapshots.0.push_back(SnapshotFrame {
                at: time.elapsed_secs(),
                worms,
            });
            while snapshots.0.len() > 40 {
                snapshots.0.pop_front();
            }
        }
    }
}

/// Ships the local steering intent at [`INPUT_HZ`].
pub fn send_input(
    time: Res<Time>,
    mut net: ResMut<NetClient>,
    player: Single<(&TargetHeading, &Boosting), With<PlayerControlled>>,
    mut accumulator: Local<f32>,
) {
    if !net.client.is_connected() {
        return;
    }
    *accumulator += time.delta_secs();
    if *accumulator < 1.0 / INPUT_HZ {
        return;
    }
    *accumulator = 0.0;
    let (target, boosting) = *player;
    net.client.send_message(
        DefaultChannel::Unreliable,
        encode(&ClientToServer::Input {
            target_heading: target.0,
            boost: boosting.0,
        }),
    );
}

pub fn send_client_packets(mut net: ResMut<NetClient>) {
    let NetClient {
        client, transport, ..
    } = &mut *net;
    if let Err(error) = transport.send_packets(client) {
        warn!("client send: {error}");
    }
}

/// Snapshot interpolation: drives every ghost's head, and feeds the result
/// into its [`WormBody`] so the body re-grows the exact path server-side
/// worms are walking. Runs on the fixed tick, in `SimSet::Move`.
pub fn drive_ghosts(
    // Snapshot frames are stamped with the *virtual* clock in `update_client`
    // (an Update system); inside FixedUpdate the plain `Time` is the fixed
    // clock, so ask for the virtual one explicitly to stay on one time axis.
    time: Res<Time<Virtual>>,
    fixed_time: Res<Time<Fixed>>,
    world: Res<WorldConfig>,
    snapshots: Res<SnapshotBuffer>,
    replicas: Res<ReplicaIndex>,
    mut ghosts: Query<(&mut Transform, &mut Heading, &mut WormMass, &mut WormBody), With<Ghost>>,
) {
    let render_time = time.elapsed_secs() - INTERP_DELAY;
    let frames = &snapshots.0;
    // Find the newest pair of frames straddling `render_time`.
    let Some(next_index) = frames.iter().position(|frame| frame.at >= render_time) else {
        return; // Everything is older than render time — hold position.
    };
    if next_index == 0 {
        return; // No older frame yet; wait for the buffer to fill.
    }
    let (previous, next) = (&frames[next_index - 1], &frames[next_index]);
    let span = (next.at - previous.at).max(1e-4);
    let t = ((render_time - previous.at) / span).clamp(0.0, 1.0);

    for snap in &next.worms {
        let Some(&entity) = replicas.worms.get(&snap.id) else {
            continue;
        };
        let Ok((mut transform, mut heading, mut mass, mut body)) = ghosts.get_mut(entity) else {
            continue;
        };
        let new_pos = Vec2::from(snap.pos);
        let (position, new_heading, new_mass) = match previous
            .worms
            .iter()
            .find(|candidate| candidate.id == snap.id)
        {
            Some(older) => {
                let old_pos = Vec2::from(older.pos);
                let position = if world.is_wrap_jump(old_pos, new_pos) {
                    // Dimension travel between snapshots: snap, don't sweep.
                    if t < 0.5 { old_pos } else { new_pos }
                } else {
                    old_pos.lerp(new_pos, t)
                };
                let heading = older.heading + shortest_angle_diff(older.heading, snap.heading) * t;
                let mass = older.mass + (snap.mass - older.mass) * t;
                (position, heading, mass)
            }
            None => (new_pos, snap.heading, snap.mass),
        };

        let old_head = body.head();
        let step = if world.is_wrap_jump(old_head, position) {
            // Across the seam the euclidean distance lies; approximate the
            // travelled arc with one tick of base movement.
            crate::game::worm::BASE_SPEED * fixed_time.delta_secs()
        } else {
            old_head.distance(position)
        };
        transform.translation.x = position.x;
        transform.translation.y = position.y;
        heading.0 = new_heading;
        mass.0 = new_mass;
        if step > 0.01 {
            let radius = radius_for_mass(new_mass);
            let keep = length_for_mass(new_mass) + spacing_for_radius(radius) * 2.0;
            body.advance(position, step, keep);
        }
    }
}
