//! Camera: smooth follow plus mass-driven zoom-out — the bigger the worm,
//! the more of the world you see.

use crate::core::world::WorldConfig;
use crate::game::components::{PlayerControlled, WormRadius};
use crate::game::worm::BASE_RADIUS;
use bevy::prelude::*;

/// Zoom-out curve: orthographic scale as a function of worm radius.
fn zoom_for_radius(radius: f32) -> f32 {
    (radius / BASE_RADIUS).powf(0.55).clamp(1.0, 2.8)
}

pub fn camera_follow(
    time: Res<Time>,
    world: Res<WorldConfig>,
    player: Single<(&Transform, &WormRadius), (With<PlayerControlled>, Without<Camera2d>)>,
    camera: Single<(&mut Transform, &mut Projection), With<Camera2d>>,
) {
    let (player_transform, radius) = *player;
    let (mut camera_transform, mut projection) = camera.into_inner();
    let target = player_transform.translation.truncate();
    let current = camera_transform.translation.truncate();

    // Exponential smoothing is frame-rate independent: `1 - exp(-k·dt)`.
    let dt = time.delta_secs();
    let follow = 1.0 - (-8.0 * dt).exp();

    // When the worm teleports across the world edge, chase-lerping would
    // sweep the camera across the whole map — snap instead.
    let new_position = if world.is_wrap_jump(current, target) {
        target
    } else {
        current.lerp(target, follow)
    };
    camera_transform.translation = new_position.extend(camera_transform.translation.z);

    if let Projection::Orthographic(ortho) = &mut *projection {
        let zoom = 1.0 - (-2.0 * dt).exp();
        ortho.scale += (zoom_for_radius(radius.0) - ortho.scale) * zoom;
    }
}

/// Returns the camera to its menu framing when leaving the arena.
pub fn reset_camera(camera: Single<(&mut Transform, &mut Projection), With<Camera2d>>) {
    let (mut transform, mut projection) = camera.into_inner();
    transform.translation = Vec3::new(0.0, 0.0, transform.translation.z);
    if let Projection::Orthographic(ortho) = &mut *projection {
        ortho.scale = 1.0;
    }
}
