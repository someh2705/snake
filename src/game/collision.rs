//! Slither-rule collisions: your head dying on *someone else's* body.
//!
//! A [`ColliderCache`] resource is rebuilt once per tick after bodies have
//! been placed; both the collision check and the bot AI read it. Brute force
//! over ~1–2k circles is microseconds of work at this scale — a spatial hash
//! would be the next step if worm counts grew tenfold.

use crate::game::components::*;
use crate::game::events::WormDied;
use bevy::prelude::*;

/// One body circle owned by some worm (heads included, so head-on collisions
/// kill both worms — each head sees the other as a collider).
#[derive(Debug, Clone, Copy)]
pub struct Collider {
    pub pos: Vec2,
    pub radius: f32,
    pub owner: Entity,
}

#[derive(Resource, Debug, Default)]
pub struct ColliderCache(pub Vec<Collider>);

pub fn rebuild_collider_cache(
    mut cache: ResMut<ColliderCache>,
    heads: Query<(Entity, &Transform, &WormRadius), With<WormBody>>,
    segments: Query<(&Transform, &WormSegment)>,
    radii: Query<&WormRadius>,
) {
    cache.0.clear();
    for (worm, transform, radius) in &heads {
        cache.0.push(Collider {
            pos: transform.translation.truncate(),
            radius: radius.0,
            owner: worm,
        });
    }
    for (transform, segment) in &segments {
        let Ok(radius) = radii.get(segment.owner) else {
            continue;
        };
        cache.0.push(Collider {
            pos: transform.translation.truncate(),
            radius: radius.0,
            owner: segment.owner,
        });
    }
}

/// Death check: a head overlapping any circle of a *different* worm dies.
/// The slightly forgiving factors (0.9 / 0.85) make deaths feel fair —
/// grazes don't kill, committed hits do.
pub fn check_collisions(
    cache: Res<ColliderCache>,
    heads: Query<(Entity, &Transform, &WormRadius), (With<WormBody>, Without<Ghost>)>,
    mut commands: Commands,
) {
    for (worm, transform, radius) in &heads {
        let head_pos = transform.translation.truncate();
        let head_radius = radius.0 * 0.9;
        let lethal = cache.0.iter().any(|collider| {
            collider.owner != worm
                && collider.pos.distance_squared(head_pos)
                    < (head_radius + collider.radius * 0.85).powi(2)
        });
        if lethal {
            commands.trigger(WormDied { worm });
        }
    }
}
