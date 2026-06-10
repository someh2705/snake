//! Local player steering: the worm chases the mouse cursor (the slither.io
//! standard) with A/D or arrow keys as a relative-turn fallback, and
//! Space/left-button to boost.
//!
//! This runs in every session mode — on the authority it feeds the simulation
//! directly; in client mode `net::client` reads the same components and ships
//! them to the server.

use crate::game::components::*;
use bevy::prelude::*;

const KEY_TURN_RATE: f32 = 4.0;

pub fn player_steering(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform)>,
    player: Single<(&Transform, &mut TargetHeading, &mut Boosting), With<PlayerControlled>>,
    mut last_cursor: Local<Option<Vec2>>,
) {
    let (transform, mut target, mut boosting) = player.into_inner();
    let (camera, camera_transform) = *camera;

    // Mouse steering — only when the cursor actually moved, so the keyboard
    // can take over without fighting a stale cursor position.
    if let Some(cursor) = window.cursor_position() {
        let moved = last_cursor.is_none_or(|previous| previous.distance(cursor) > 1.0);
        if moved {
            *last_cursor = Some(cursor);
            if let Ok(world_point) = camera.viewport_to_world_2d(camera_transform, cursor) {
                let to_cursor = world_point - transform.translation.truncate();
                // A dead zone around the head avoids angle jitter.
                if to_cursor.length_squared() > 12.0 * 12.0 {
                    target.0 = to_cursor.to_angle();
                }
            }
        }
    }

    // Keyboard steering: relative turn.
    let mut turn = 0.0;
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        turn += 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        turn -= 1.0;
    }
    if turn != 0.0 {
        target.0 += turn * KEY_TURN_RATE * time.delta_secs();
    }

    boosting.0 = keys.pressed(KeyCode::Space) || mouse.pressed(MouseButton::Left);
}
