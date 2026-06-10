//! Snake movement — one grid step per fixed simulation tick.

use crate::core::grid::GridPosition;
use crate::game::resources::{DirectionQueue, LastTailPosition, SnakeBody};
use bevy::prelude::*;

/// Advances the snake by one cell: the head steps in the current direction
/// and every other segment moves into its predecessor's cell.
///
/// The move is applied optimistically — collision checks run *after* this
/// system (`TickSet::Collide`), and on a fatal collision the whole simulation
/// freezes via the `GamePhase::GameOver` transition, leaving the head visibly
/// crashed into whatever killed it.
pub fn move_snake(
    mut direction: ResMut<DirectionQueue>,
    body: Res<SnakeBody>,
    mut last_tail: ResMut<LastTailPosition>,
    mut positions: Query<&mut GridPosition>,
) {
    let step = direction.advance().delta();
    let segments = &body.0;
    let Some(&head) = segments.front() else {
        return;
    };

    // Remember the cell the tail is about to vacate; `grow_snake` extends
    // the body there if food was eaten this tick.
    if let Some(&tail) = segments.back()
        && let Ok(tail_position) = positions.get(tail)
    {
        last_tail.0 = Some(tail_position.0);
    }

    // Shift segments back-to-front so each reads its predecessor's cell
    // before that cell is overwritten.
    for follower in (1..segments.len()).rev() {
        let Ok(target) = positions.get(segments[follower - 1]).copied() else {
            continue;
        };
        if let Ok(mut position) = positions.get_mut(segments[follower]) {
            *position = target;
        }
    }

    if let Ok(mut head_position) = positions.get_mut(head) {
        head_position.0 += step;
    }
}
