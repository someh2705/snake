//! Gameplay components for the worm arena.

use bevy::prelude::*;
use std::collections::VecDeque;

use crate::core::world::WorldConfig;

/// Stable identifier shared across the network. Visual color is derived from
/// it (`theme::WORM_COLORS[id % 8]`).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WormId(pub u32);

/// Display name rendered above the worm.
#[derive(Component, Debug, Clone)]
pub struct WormName(pub String);

/// Current movement direction in radians (0 = +X, counter-clockwise).
#[derive(Component, Debug, Clone, Copy)]
pub struct Heading(pub f32);

/// Direction the worm is steering toward; movement turns `Heading` toward
/// this at a girth-limited rate, giving the smooth 360° steering feel.
#[derive(Component, Debug, Clone, Copy)]
pub struct TargetHeading(pub f32);

/// Mass (the score). Eating grows it, boosting drains it; girth, body length
/// and camera zoom all derive from it.
#[derive(Component, Debug, Clone, Copy)]
pub struct WormMass(pub f32);

/// Cached collision/visual radius derived from mass once per tick.
#[derive(Component, Debug, Clone, Copy)]
pub struct WormRadius(pub f32);

/// Whether the boost key is held (and the worm is allowed to boost).
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Boosting(pub bool);

/// The local player's worm. In client mode this sits on the snapshot-driven
/// ghost of the player so camera/HUD/input keep working unchanged.
#[derive(Component, Debug, Default)]
pub struct PlayerControlled;

/// A bot worm steered by `ai::ai_steer`. Only exists on the authority.
#[derive(Component, Debug)]
pub struct AiControlled {
    /// Bots re-evaluate their direction a few times per second, not every
    /// tick — cheaper and it reads as more organic, less twitchy.
    pub think: Timer,
}

impl Default for AiControlled {
    fn default() -> Self {
        Self {
            think: Timer::from_seconds(0.2, TimerMode::Repeating),
        }
    }
}

/// Host side: this worm is steered by a connected remote client.
#[derive(Component, Debug)]
pub struct NetControlled {
    pub client: u64,
}

/// Client side: this worm is a replica driven by interpolated snapshots —
/// no local simulation ever touches it.
#[derive(Component, Debug, Default)]
pub struct Ghost;

/// One body circle. Position is recomputed from the owner's path every tick.
#[derive(Component, Debug)]
pub struct WormSegment {
    pub owner: Entity,
}

/// A floating name label following a worm head.
#[derive(Component, Debug)]
pub struct LabelOf(pub Entity);

/// A food pellet.
#[derive(Component, Debug)]
pub struct Food {
    pub id: u32,
    pub value: f32,
}

/// Bot respawn countdown, spawned when an AI worm dies.
#[derive(Component, Debug)]
pub struct AiRespawn(pub Timer);

/// Drops boost-trail pellets at a fixed cadence while boosting.
#[derive(Component, Debug)]
pub struct BoostTrail(pub Timer);

impl Default for BoostTrail {
    fn default() -> Self {
        Self(Timer::from_seconds(0.25, TimerMode::Repeating))
    }
}

/// A point on a worm's travelled path. `step` is the arc distance from this
/// point to the *next older* one (0 for the oldest point).
#[derive(Debug, Clone, Copy)]
pub struct PathPoint {
    pub pos: Vec2,
    pub step: f32,
}

/// The worm's body model: the head's travelled path, sampled back at fixed
/// arc intervals to place the body segments.
///
/// This is the slither.io body trick — the body is *derived from where the
/// head has been*, so moving a 100-segment worm costs appending one point per
/// tick, and (crucially for multiplayer) a remote replica can rebuild the
/// whole body from nothing but the streamed head positions.
#[derive(Component, Debug)]
pub struct WormBody {
    /// Newest point first (the head's current position).
    path: VecDeque<PathPoint>,
    /// Total arc length currently stored in `path`.
    path_len: f32,
    /// Segment entities, head-adjacent first. Managed by `worm::update_bodies`.
    pub segments: Vec<Entity>,
}

impl WormBody {
    pub fn new(head: Vec2) -> Self {
        let mut path = VecDeque::with_capacity(256);
        path.push_front(PathPoint {
            pos: head,
            step: 0.0,
        });
        Self {
            path,
            path_len: 0.0,
            segments: Vec::new(),
        }
    }

    /// Records one tick of head movement. `step` must be the arc distance
    /// actually travelled (NOT the euclidean distance, which lies across a
    /// world-wrap teleport). Old points beyond `keep_len` are dropped.
    pub fn advance(&mut self, pos: Vec2, step: f32, keep_len: f32) {
        self.path.push_front(PathPoint { pos, step });
        self.path_len += step;
        while self.path.len() > 2 {
            let second_last = self.path.len() - 2;
            let removable = self.path[second_last].step;
            if self.path_len - removable < keep_len {
                break;
            }
            self.path.pop_back();
            self.path_len -= removable;
            let last = self.path.len() - 1;
            self.path[last].step = 0.0;
        }
    }

    /// The current head position (newest path point).
    pub fn head(&self) -> Vec2 {
        self.path.front().map(|p| p.pos).unwrap_or(Vec2::ZERO)
    }

    /// The current tail position (oldest path point).
    pub fn tail(&self) -> Vec2 {
        self.path.back().map(|p| p.pos).unwrap_or(Vec2::ZERO)
    }

    /// Walks the path once and returns `count` positions spaced `spacing`
    /// apart behind the head. Interpolates between path points, except across
    /// a world-wrap teleport where it snaps to the nearer side instead of
    /// cutting through the middle of the map.
    pub fn sample_segments(&self, spacing: f32, count: usize, world: &WorldConfig) -> Vec<Vec2> {
        let mut out = Vec::with_capacity(count);
        let mut next_arc = spacing;
        let mut acc = 0.0;
        'walk: for i in 0..self.path.len().saturating_sub(1) {
            let step = self.path[i].step;
            while acc + step >= next_arc {
                let a = self.path[i].pos;
                let b = self.path[i + 1].pos;
                let pos = if step <= 1e-4 {
                    a
                } else {
                    let t = ((next_arc - acc) / step).clamp(0.0, 1.0);
                    if world.is_wrap_jump(a, b) {
                        if t < 0.5 { a } else { b }
                    } else {
                        a.lerp(b, t)
                    }
                };
                out.push(pos);
                next_arc += spacing;
                if out.len() == count {
                    break 'walk;
                }
            }
            acc += step;
        }
        // Path shorter than the body (right after spawning/growing): stack
        // the remaining segments on the tail; they unfold as the worm moves.
        while out.len() < count {
            out.push(self.tail());
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn straight_body() -> WormBody {
        // Head walks +X in 10-unit steps: tail at x=0, head at x=50.
        let mut body = WormBody::new(Vec2::ZERO);
        for i in 1..=5 {
            body.advance(Vec2::new(i as f32 * 10.0, 0.0), 10.0, 1000.0);
        }
        body
    }

    #[test]
    fn segments_sample_back_along_the_path() {
        let world = WorldConfig {
            half_extent: 1000.0,
        };
        let body = straight_body();
        let segments = body.sample_segments(15.0, 3, &world);
        assert_eq!(segments[0], Vec2::new(35.0, 0.0));
        assert_eq!(segments[1], Vec2::new(20.0, 0.0));
        assert_eq!(segments[2], Vec2::new(5.0, 0.0));
    }

    #[test]
    fn path_is_trimmed_to_keep_len() {
        let mut body = WormBody::new(Vec2::ZERO);
        for i in 1..=100 {
            body.advance(Vec2::new(i as f32 * 10.0, 0.0), 10.0, 50.0);
        }
        // 50 units of path at 10-unit steps -> about 6-7 points retained.
        assert!(body.path.len() <= 8, "path kept {} points", body.path.len());
    }
}
