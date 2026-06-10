//! Continuous worm movement on the torus. Authority-only: in client mode
//! every worm is snapshot-driven instead (see `net::client`).

use crate::core::world::WorldConfig;
use crate::game::Z_HEAD;
use crate::game::components::*;
use crate::game::worm::{
    MIN_BOOST_MASS, length_for_mass, radius_for_mass, shortest_angle_diff, spacing_for_radius,
    speed, turn_rate_for_radius,
};
use bevy::prelude::*;

/// One simulation tick: turn toward the target heading at a girth-limited
/// rate, advance at (boost) speed, wrap across the world edge, and record the
/// step into the body path.
pub fn move_worms(
    time: Res<Time>,
    world: Res<WorldConfig>,
    mut worms: Query<
        (
            &mut Transform,
            &mut Heading,
            &TargetHeading,
            &Boosting,
            &WormMass,
            &mut WormBody,
        ),
        Without<Ghost>,
    >,
) {
    let dt = time.delta_secs();
    for (mut transform, mut heading, target, boosting, mass, mut body) in &mut worms {
        let radius = radius_for_mass(mass.0);
        let max_turn = turn_rate_for_radius(radius) * dt;
        let diff = shortest_angle_diff(heading.0, target.0);
        heading.0 += diff.clamp(-max_turn, max_turn);

        let can_boost = boosting.0 && mass.0 > MIN_BOOST_MASS;
        let step = speed(can_boost) * dt;
        let direction = Vec2::from_angle(heading.0);
        let position = world.wrap(transform.translation.truncate() + direction * step);

        transform.translation = position.extend(Z_HEAD);
        let keep_len = length_for_mass(mass.0) + spacing_for_radius(radius) * 2.0;
        body.advance(position, step, keep_len);
    }
}
