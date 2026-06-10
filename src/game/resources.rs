//! Gameplay resources.
//!
//! Why resources and not components? The segment *order* of the snake is a
//! single ordered collection with one owner — exactly what a resource models.
//! Storing an index on each segment component instead would scatter one fact
//! across many entities and force O(n) re-indexing on every move.

use super::components::MoveDirection;
use bevy::prelude::*;
use std::collections::VecDeque;

/// Snake segment entities, ordered head-first.
#[derive(Resource, Debug, Default)]
pub struct SnakeBody(pub VecDeque<Entity>);

/// Points collected in the current run.
#[derive(Resource, Debug, Default)]
pub struct Score(pub u32);

/// The grid cell vacated by the tail on the most recent movement tick.
/// `grow_snake` spawns the new segment there, which is exactly where a
/// growing snake's body extends.
#[derive(Resource, Debug, Default)]
pub struct LastTailPosition(pub Option<IVec2>);

/// Maximum number of turns that can be buffered between movement ticks.
/// Two is the sweet spot: it makes fast S-curves feel responsive without
/// letting inputs pile up into surprising queued moves.
const MAX_QUEUED_TURNS: usize = 2;

/// Buffers direction input between fixed simulation ticks.
///
/// Input is sampled every frame (`Update`, often 100+ Hz) while the snake
/// only moves a few times per second (`FixedUpdate`). This queue decouples
/// the two rates so no keypress is ever lost, and rejects 180° reversals —
/// including the classic "two quick keys within one tick" trick that would
/// otherwise let the snake run back through its own neck.
#[derive(Resource, Debug)]
pub struct DirectionQueue {
    current: MoveDirection,
    queue: VecDeque<MoveDirection>,
}

impl Default for DirectionQueue {
    fn default() -> Self {
        Self {
            current: MoveDirection::Right,
            queue: VecDeque::with_capacity(MAX_QUEUED_TURNS),
        }
    }
}

impl DirectionQueue {
    /// Buffers a turn request. Repeats of the pending direction and 180°
    /// reversals are ignored; so is anything beyond the queue capacity.
    pub fn push(&mut self, direction: MoveDirection) {
        let reference = self.queue.back().copied().unwrap_or(self.current);
        if direction == reference || direction == reference.opposite() {
            return;
        }
        if self.queue.len() < MAX_QUEUED_TURNS {
            self.queue.push_back(direction);
        }
    }

    /// Consumes the next buffered turn (if any) and returns the direction the
    /// snake moves this tick. Called exactly once per movement tick.
    pub fn advance(&mut self) -> MoveDirection {
        if let Some(next) = self.queue.pop_front() {
            self.current = next;
        }
        self.current
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use MoveDirection::*;

    #[test]
    fn rejects_immediate_reversal() {
        let mut q = DirectionQueue::default(); // moving Right
        q.push(Left);
        assert_eq!(q.advance(), Right);
    }

    #[test]
    fn rejects_reversal_through_queued_turn() {
        let mut q = DirectionQueue::default(); // moving Right
        q.push(Up);
        q.push(Down); // would reverse the queued Up — must be ignored
        assert_eq!(q.advance(), Up);
        assert_eq!(q.advance(), Up);
    }

    #[test]
    fn buffers_fast_s_curve() {
        let mut q = DirectionQueue::default(); // moving Right
        q.push(Up);
        q.push(Right);
        assert_eq!(q.advance(), Up);
        assert_eq!(q.advance(), Right);
    }
}
