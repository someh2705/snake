//! Food pellets: spawning, suction, eating, and the boost-trail drain.
//!
//! Every authority-side spawn/eat is also recorded in the [`FoodLedger`] so
//! the host's network broadcaster can replicate it; in solo mode the ledger
//! is simply cleared each tick.

use crate::core::states::AppScreen;
use crate::core::world::{GameRng, WorldConfig};
use crate::game::Z_FOOD;
use crate::game::components::*;
use crate::game::events::FoodEaten;
use crate::game::worm::{BOOST_DRAIN_PER_SEC, MIN_BOOST_MASS, VisualAssets};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

/// Pellets the authority keeps alive on the map.
pub const TARGET_FOOD: usize = 350;
/// New pellets per tick cap, so a mass die-off refills gradually.
const MAX_SPAWN_PER_TICK: usize = 25;
/// Pellets get sucked toward a head within this many head-radii.
const ATTRACT_RADII: f32 = 4.0;
const SUCTION_SPEED: f32 = 320.0;

/// Allocates network-stable pellet ids.
#[derive(Resource, Debug, Default)]
pub struct FoodIdGen(u32);

impl FoodIdGen {
    pub fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(1);
        self.0
    }
}

/// Pellet id → entity, needed to apply server "pellet eaten" messages.
#[derive(Resource, Debug, Default)]
pub struct FoodIndex(pub HashMap<u32, Entity>);

/// Per-tick record of authority-side food changes, drained by the host's
/// broadcaster (or cleared in solo).
#[derive(Resource, Debug, Default)]
pub struct FoodLedger {
    pub spawned: Vec<(u32, Vec2, f32)>,
    pub eaten: Vec<u32>,
}

/// Spawns the pellet entity and registers it in the index. Shared by the
/// authority paths below and by the net client applying server spawns.
pub fn spawn_food_entity(
    commands: &mut Commands,
    assets: &VisualAssets,
    index: &mut FoodIndex,
    id: u32,
    position: Vec2,
    value: f32,
) {
    let radius = 3.5 + value * 1.5;
    let entity = commands
        .spawn((
            Food { id, value },
            Mesh2d(assets.unit_circle.clone()),
            MeshMaterial2d(assets.food_material(value)),
            Transform::from_translation(position.extend(Z_FOOD)).with_scale(Vec3::splat(radius)),
            DespawnOnExit(AppScreen::InGame),
        ))
        .id();
    index.0.insert(id, entity);
}

/// Authority food spawn: entity + ledger entry.
pub fn spawn_food_authority(
    commands: &mut Commands,
    assets: &VisualAssets,
    index: &mut FoodIndex,
    ledger: &mut FoodLedger,
    ids: &mut FoodIdGen,
    position: Vec2,
    value: f32,
) {
    let id = ids.next();
    spawn_food_entity(commands, assets, index, id, position, value);
    ledger.spawned.push((id, position, value));
}

/// Keeps the map stocked with pellets (authority only).
#[expect(
    clippy::too_many_arguments,
    reason = "systems declare their data dependencies as parameters"
)]
pub fn maintain_food(
    mut commands: Commands,
    assets: Res<VisualAssets>,
    world: Res<WorldConfig>,
    mut rng: ResMut<GameRng>,
    mut index: ResMut<FoodIndex>,
    mut ledger: ResMut<FoodLedger>,
    mut ids: ResMut<FoodIdGen>,
    food: Query<(), With<Food>>,
) {
    let missing = TARGET_FOOD.saturating_sub(food.iter().count());
    for _ in 0..missing.min(MAX_SPAWN_PER_TICK) {
        let position = world.random_point(&mut rng);
        let value = 1.0 + rng.unit() * 2.0;
        spawn_food_authority(
            &mut commands,
            &assets,
            &mut index,
            &mut ledger,
            &mut ids,
            position,
            value,
        );
    }
}

/// Suction + eating (authority only). Pellets inside the attract radius slide
/// toward the head; pellets touching it are swallowed and fan out through the
/// [`FoodEaten`] message.
pub fn attract_and_eat_food(
    time: Res<Time>,
    mut commands: Commands,
    worms: Query<(Entity, &Transform, &WormRadius), (With<WormBody>, Without<Food>)>,
    mut food: Query<(Entity, &Food, &mut Transform), Without<WormBody>>,
    mut index: ResMut<FoodIndex>,
    mut ledger: ResMut<FoodLedger>,
    mut eaten_writer: MessageWriter<FoodEaten>,
) {
    let dt = time.delta_secs();
    for (food_entity, food, mut food_transform) in &mut food {
        let food_pos = food_transform.translation.truncate();
        for (worm, worm_transform, radius) in &worms {
            let head = worm_transform.translation.truncate();
            let distance = head.distance(food_pos);
            if distance < radius.0 + food_transform.scale.x + 2.0 {
                commands.entity(food_entity).despawn();
                index.0.remove(&food.id);
                ledger.eaten.push(food.id);
                eaten_writer.write(FoodEaten {
                    worm,
                    value: food.value,
                });
                break;
            }
            let attract = radius.0 * ATTRACT_RADII;
            if distance < attract {
                let pull = (head - food_pos) / distance * SUCTION_SPEED * dt;
                food_transform.translation += pull.extend(0.0);
            }
        }
    }
}

/// `FoodEaten` consumer: grow the eater.
pub fn apply_food_mass(mut eaten: MessageReader<FoodEaten>, mut worms: Query<&mut WormMass>) {
    for event in eaten.read() {
        if let Ok(mut mass) = worms.get_mut(event.worm) {
            mass.0 += event.value;
        }
    }
}

/// Boost economics (authority only): boosting drains mass and leaves a trail
/// of pellets behind the tail — exactly the mass you lost, ready to be
/// re-eaten by whoever dares.
#[expect(
    clippy::too_many_arguments,
    reason = "systems declare their data dependencies as parameters"
)]
pub fn boost_drain(
    time: Res<Time>,
    mut commands: Commands,
    assets: Res<VisualAssets>,
    mut index: ResMut<FoodIndex>,
    mut ledger: ResMut<FoodLedger>,
    mut ids: ResMut<FoodIdGen>,
    mut rng: ResMut<GameRng>,
    mut worms: Query<(&Boosting, &mut WormMass, &mut BoostTrail, &WormBody), Without<Ghost>>,
) {
    let dt = time.delta_secs();
    for (boosting, mut mass, mut trail, body) in &mut worms {
        if !(boosting.0 && mass.0 > MIN_BOOST_MASS) {
            trail.0.reset();
            continue;
        }
        mass.0 = (mass.0 - BOOST_DRAIN_PER_SEC * dt).max(MIN_BOOST_MASS * 0.5);
        trail.0.tick(time.delta());
        if trail.0.just_finished() {
            let jitter = Vec2::new(rng.range_f32(-4.0, 4.0), rng.range_f32(-4.0, 4.0));
            spawn_food_authority(
                &mut commands,
                &assets,
                &mut index,
                &mut ledger,
                &mut ids,
                body.tail() + jitter,
                1.5,
            );
        }
    }
}
