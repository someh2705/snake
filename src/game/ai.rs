//! Bot steering: sampled-direction scoring.
//!
//! A few times per second each bot scores a fan of candidate directions —
//! food pulls a direction's score up, nearby enemy bodies push it down, big
//! turns cost a little — and steers toward the winner. Three weighted terms
//! produce surprisingly lifelike behavior: bots chase pellets, swerve around
//! worms, panic-boost out of dead ends, and wander when nothing matters.

use crate::core::world::GameRng;
use crate::game::collision::ColliderCache;
use crate::game::components::*;
use crate::game::worm::shortest_angle_diff;
use bevy::prelude::*;
use std::f32::consts::TAU;

const CANDIDATE_DIRECTIONS: usize = 16;
/// How far ahead a bot worries about bodies in its path.
const LOOKAHEAD: f32 = 340.0;
/// How far away food still attracts a bot.
const FOOD_SIGHT: f32 = 520.0;
const DANGER_WEIGHT: f32 = 120.0;
const FOOD_WEIGHT: f32 = 7.0;
const TURN_PENALTY: f32 = 5.0;
/// Boost away when the best direction still smells this dangerous.
const PANIC_DANGER: f32 = 45.0;

pub fn ai_steer(
    time: Res<Time>,
    cache: Res<ColliderCache>,
    food: Query<(&Transform, &Food)>,
    mut rng: ResMut<GameRng>,
    mut bots: Query<(
        Entity,
        &Transform,
        &Heading,
        &WormRadius,
        &WormMass,
        &mut TargetHeading,
        &mut Boosting,
        &mut AiControlled,
    )>,
) {
    for (bot, transform, heading, radius, mass, mut target, mut boosting, mut ai) in &mut bots {
        ai.think.tick(time.delta());
        if !ai.think.just_finished() {
            continue;
        }
        let position = transform.translation.truncate();

        let mut best_angle = heading.0;
        let mut best_score = f32::MIN;
        let mut best_danger = 0.0;
        for k in 0..CANDIDATE_DIRECTIONS {
            let angle = k as f32 * TAU / CANDIDATE_DIRECTIONS as f32;
            let direction = Vec2::from_angle(angle);

            let mut danger = 0.0;
            for collider in cache.0.iter().filter(|c| c.owner != bot) {
                let offset = collider.pos - position;
                let along = offset.dot(direction);
                if !(0.0..LOOKAHEAD).contains(&along) {
                    continue;
                }
                let lateral = (offset - direction * along).length();
                if lateral < collider.radius + radius.0 + 18.0 {
                    danger += (LOOKAHEAD - along) / LOOKAHEAD;
                }
            }
            danger *= DANGER_WEIGHT;

            let mut food_score = 0.0;
            for (food_transform, pellet) in &food {
                let offset = food_transform.translation.truncate() - position;
                let distance = offset.length();
                if distance < FOOD_SIGHT && offset.dot(direction) > distance * 0.5 {
                    food_score += pellet.value * (1.0 - distance / FOOD_SIGHT);
                }
            }
            food_score *= FOOD_WEIGHT;

            let turn_cost = shortest_angle_diff(heading.0, angle).abs() * TURN_PENALTY;
            let score = food_score - danger - turn_cost + rng.range_f32(0.0, 2.0);
            if score > best_score {
                best_score = score;
                best_angle = angle;
                best_danger = danger;
            }
        }

        target.0 = best_angle;
        // Burn mass to escape only when cornered and big enough to afford it.
        boosting.0 = best_danger > PANIC_DANGER && mass.0 > 40.0;
    }
}
