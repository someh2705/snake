//! Death handling: the [`WormDied`] observer plus bot respawns.

use crate::core::session::SessionMode;
use crate::core::states::GamePhase;
use crate::core::world::{GameRng, WorldConfig};
use crate::game::components::*;
use crate::game::events::WormDied;
use crate::game::food::{FoodIdGen, FoodIndex, FoodLedger, spawn_food_authority};
use crate::game::resources::{DeathLedger, Score, WormIdGen};
use crate::game::worm::{START_MASS, VisualAssets, WormSpawnParams, spawn_worm};
use bevy::prelude::*;
use std::f32::consts::TAU;

const AI_RESPAWN_SECONDS: f32 = 3.0;
const AI_NAMES: [&str; 8] = [
    "Wiggles", "Noodle", "Sprout", "Doodle", "Slinky", "Zigzag", "Curly", "Tangle",
];

/// Observer for [`WormDied`]: converts the corpse into pellets (authority),
/// despawns the worm with its segments and label, and routes the consequence
/// — player death ends the run, bot death schedules a respawn, remote player
/// death is queued for the network broadcaster.
#[expect(
    clippy::too_many_arguments,
    reason = "observers are systems; they declare their dependencies as parameters"
)]
pub fn on_worm_died(
    died: On<WormDied>,
    mode: Res<SessionMode>,
    mut commands: Commands,
    assets: Res<VisualAssets>,
    mut rng: ResMut<GameRng>,
    mut food_index: ResMut<FoodIndex>,
    mut food_ledger: ResMut<FoodLedger>,
    mut food_ids: ResMut<FoodIdGen>,
    mut deaths: ResMut<DeathLedger>,
    mut score: ResMut<Score>,
    mut next_phase: ResMut<NextState<GamePhase>>,
    worms: Query<(
        &WormId,
        &WormMass,
        &WormBody,
        Has<PlayerControlled>,
        Has<AiControlled>,
        Option<&NetControlled>,
    )>,
    segments: Query<&Transform, With<WormSegment>>,
    labels: Query<(Entity, &LabelOf)>,
) {
    let worm = died.worm;
    let Ok((id, mass, body, is_player, is_ai, net)) = worms.get(worm) else {
        return; // Already handled (e.g. both colliding heads reported death).
    };
    info!("worm {} died with mass {:.0}", id.0, mass.0);

    let authority = !matches!(*mode, SessionMode::Client { .. });
    if authority {
        // The slither payoff: the corpse becomes a feast. Every other
        // segment drops a pellet worth a share of the worm's mass.
        let drops: Vec<Vec2> = body
            .segments
            .iter()
            .step_by(2)
            .filter_map(|segment| segments.get(*segment).ok())
            .map(|transform| transform.translation.truncate())
            .collect();
        if !drops.is_empty() {
            let value = (mass.0 * 0.6 / drops.len() as f32).clamp(1.0, 10.0);
            for position in drops {
                let jitter = Vec2::new(rng.range_f32(-6.0, 6.0), rng.range_f32(-6.0, 6.0));
                spawn_food_authority(
                    &mut commands,
                    &assets,
                    &mut food_index,
                    &mut food_ledger,
                    &mut food_ids,
                    position + jitter,
                    value,
                );
            }
        }
    }

    deaths.0.push((id.0, net.map(|n| n.client)));

    for segment in &body.segments {
        commands.entity(*segment).despawn();
    }
    for (label, label_of) in &labels {
        if label_of.0 == worm {
            commands.entity(label).despawn();
        }
    }
    commands.entity(worm).despawn();

    if is_player {
        score.0 = mass.0 as u32;
        next_phase.set(GamePhase::GameOver);
    } else if is_ai && authority {
        commands.spawn(AiRespawn(Timer::from_seconds(
            AI_RESPAWN_SECONDS,
            TimerMode::Once,
        )));
    }
}

/// Brings bots back a few seconds after they die (authority only).
pub fn respawn_ai(
    time: Res<Time>,
    mut commands: Commands,
    assets: Res<VisualAssets>,
    world: Res<WorldConfig>,
    mut rng: ResMut<GameRng>,
    mut ids: ResMut<WormIdGen>,
    mut timers: Query<(Entity, &mut AiRespawn)>,
) {
    for (entity, mut respawn) in &mut timers {
        respawn.0.tick(time.delta());
        if !respawn.0.is_finished() {
            continue;
        }
        commands.entity(entity).despawn();
        let id = ids.next();
        let name = AI_NAMES[id as usize % AI_NAMES.len()];
        let worm = spawn_worm(
            &mut commands,
            &assets,
            WormSpawnParams {
                id,
                name: name.to_owned(),
                position: world.random_point(&mut rng),
                heading: rng.range_f32(0.0, TAU),
                mass: START_MASS,
            },
        );
        commands.entity(worm).insert(AiControlled::default());
    }
}
