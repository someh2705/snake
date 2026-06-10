//! The toroidal arena.
//!
//! The world is a large square; crossing any edge teleports you to the
//! opposite side ("dimension travel"). All gameplay math that cares about
//! positions goes through [`WorldConfig`] so the wrap rule lives in one place.

use bevy::prelude::*;
use std::time::{SystemTime, UNIX_EPOCH};

/// Size and topology of the arena.
#[derive(Resource, Debug, Clone, Copy)]
pub struct WorldConfig {
    /// The world spans `[-half_extent, half_extent]` on both axes.
    pub half_extent: f32,
}

impl Default for WorldConfig {
    fn default() -> Self {
        Self {
            half_extent: 2000.0,
        }
    }
}

impl WorldConfig {
    /// Full side length of the world.
    pub fn size(&self) -> f32 {
        self.half_extent * 2.0
    }

    /// Wraps a position onto the torus: leaving one edge re-enters from the
    /// opposite one.
    pub fn wrap(&self, position: Vec2) -> Vec2 {
        let size = self.size();
        let wrap_axis = |v: f32| {
            let mut v = (v + self.half_extent).rem_euclid(size) - self.half_extent;
            // rem_euclid maps exactly +half to -half; keep values stable.
            if v < -self.half_extent {
                v += size;
            }
            v
        };
        Vec2::new(wrap_axis(position.x), wrap_axis(position.y))
    }

    /// Whether two points are far enough apart that the segment between them
    /// crossed the world boundary (i.e. one of them teleported).
    pub fn is_wrap_jump(&self, a: Vec2, b: Vec2) -> bool {
        let d = a - b;
        d.x.abs() > self.half_extent || d.y.abs() > self.half_extent
    }

    /// A uniformly random point in the world.
    pub fn random_point(&self, rng: &mut GameRng) -> Vec2 {
        Vec2::new(
            rng.range_f32(-self.half_extent, self.half_extent),
            rng.range_f32(-self.half_extent, self.half_extent),
        )
    }
}

/// Tiny xorshift64* PRNG. Deliberately hand-rolled instead of pulling in the
/// `rand` crate: gameplay needs "looks random", not statistical quality.
#[derive(Resource, Debug)]
pub struct GameRng(u64);

impl Default for GameRng {
    fn default() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        // xorshift state must never be zero.
        Self(seed | 1)
    }
}

impl GameRng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform float in `[0, 1)`.
    pub fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Uniform float in `[lo, hi)`.
    pub fn range_f32(&mut self, lo: f32, hi: f32) -> f32 {
        lo + self.unit() * (hi - lo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> WorldConfig {
        WorldConfig { half_extent: 100.0 }
    }

    #[test]
    fn wrap_teleports_to_opposite_edge() {
        let w = world();
        assert_eq!(w.wrap(Vec2::new(105.0, 0.0)).x, -95.0);
        assert_eq!(w.wrap(Vec2::new(-105.0, 0.0)).x, 95.0);
        assert_eq!(w.wrap(Vec2::new(50.0, -130.0)).y, 70.0);
    }

    #[test]
    fn wrap_is_identity_inside_world() {
        let w = world();
        let p = Vec2::new(-99.0, 42.0);
        assert_eq!(w.wrap(p), p);
    }

    #[test]
    fn wrap_jump_detection() {
        let w = world();
        assert!(w.is_wrap_jump(Vec2::new(99.0, 0.0), Vec2::new(-99.0, 0.0)));
        assert!(!w.is_wrap_jump(Vec2::new(10.0, 0.0), Vec2::new(20.0, 0.0)));
    }
}
