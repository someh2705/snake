//! Direction input. Runs every frame in `Update` so that no keypress can
//! fall between two fixed simulation ticks; the `DirectionQueue` resource
//! carries the buffered turns over to `FixedUpdate`.

use crate::game::components::MoveDirection;
use crate::game::resources::DirectionQueue;
use bevy::prelude::*;

const BINDINGS: [(KeyCode, MoveDirection); 8] = [
    (KeyCode::ArrowUp, MoveDirection::Up),
    (KeyCode::KeyW, MoveDirection::Up),
    (KeyCode::ArrowDown, MoveDirection::Down),
    (KeyCode::KeyS, MoveDirection::Down),
    (KeyCode::ArrowLeft, MoveDirection::Left),
    (KeyCode::KeyA, MoveDirection::Left),
    (KeyCode::ArrowRight, MoveDirection::Right),
    (KeyCode::KeyD, MoveDirection::Right),
];

pub fn queue_direction_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut direction: ResMut<DirectionQueue>,
) {
    for (key, dir) in BINDINGS {
        if keys.just_pressed(key) {
            direction.push(dir);
        }
    }
}
