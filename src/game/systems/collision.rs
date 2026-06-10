//! Post-move collision detection. Fatal collisions trigger the [`GameOver`]
//! observer event; eating food writes the buffered [`FoodEaten`] message for
//! the `TickSet::Consume` systems to fan out on.

use crate::core::grid::{GridConfig, GridPosition};
use crate::game::components::{Food, SnakeHead, SnakeSegment};
use crate::game::events::{FoodEaten, GameOver, GameOverCause};
use crate::game::resources::Score;
use bevy::prelude::*;

pub fn check_collisions(
    grid: Res<GridConfig>,
    head: Single<(Entity, &GridPosition), With<SnakeHead>>,
    segments: Query<(Entity, &GridPosition), With<SnakeSegment>>,
    food: Single<&GridPosition, With<Food>>,
    score: Res<Score>,
    mut eaten: MessageWriter<FoodEaten>,
    mut commands: Commands,
) {
    let (head_entity, head_position) = *head;

    if !grid.contains(head_position.0) {
        commands.trigger(GameOver {
            cause: GameOverCause::HitWall,
            score: score.0,
        });
        return;
    }

    let bit_itself = segments
        .iter()
        .any(|(entity, position)| entity != head_entity && position.0 == head_position.0);
    if bit_itself {
        commands.trigger(GameOver {
            cause: GameOverCause::HitSelf,
            score: score.0,
        });
        return;
    }

    if food.0 == head_position.0 {
        eaten.write(FoodEaten);
    }
}
