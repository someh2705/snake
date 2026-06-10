//! Persistence layer.
//!
//! Everything that touches the file system lives here, isolated from game
//! logic. Systems interact with plain resources; the resources own the IO.

mod leaderboard;

pub use leaderboard::{Leaderboard, ScoreEntry};
