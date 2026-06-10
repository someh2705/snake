//! Leaderboard storage with RON-file persistence.
//!
//! Design notes for the learning reader:
//!
//! - This module is plain Rust — it defines no systems and imports nothing
//!   from the schedule. The [`Leaderboard`] *resource* is the boundary
//!   between the ECS world and the disk.
//! - The on-disk shape ([`LeaderboardFile`]) is a separate struct from the
//!   live resource so runtime concerns (the save path) never leak into the
//!   file format, and the format can evolve independently.
//! - IO failures are never fatal: a corrupt or missing save file degrades to
//!   an empty leaderboard with a log message. No `unwrap`/`expect` anywhere.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::{fs, io::ErrorKind, path::PathBuf};

/// The leaderboard keeps only the best `MAX_ENTRIES` scores.
pub const MAX_ENTRIES: usize = 10;

/// One finished run.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ScoreEntry {
    pub name: String,
    pub score: u32,
}

/// Serialized shape of the save file.
#[derive(Serialize, Deserialize, Default)]
struct LeaderboardFile {
    entries: Vec<ScoreEntry>,
}

/// Top scores, sorted from best to worst. Persisted to a RON file on every
/// successful [`submit`](Self::submit).
#[derive(Resource, Debug)]
pub struct Leaderboard {
    entries: Vec<ScoreEntry>,
    path: PathBuf,
}

impl Leaderboard {
    /// Loads the leaderboard from `path`, falling back to an empty one if the
    /// file is missing (normal on first run) or unreadable.
    pub fn load_or_default(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let entries = match fs::read_to_string(&path) {
            Ok(text) => match ron::from_str::<LeaderboardFile>(&text) {
                Ok(file) => file.entries,
                Err(error) => {
                    warn!(
                        "could not parse leaderboard file {}: {error}; starting empty",
                        path.display()
                    );
                    Vec::new()
                }
            },
            Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
            Err(error) => {
                warn!(
                    "could not read leaderboard file {}: {error}; starting empty",
                    path.display()
                );
                Vec::new()
            }
        };
        Self { entries, path }
    }

    /// Records a finished run and persists the result.
    ///
    /// Returns the 0-based rank the entry landed at, or `None` if the score
    /// did not make the top [`MAX_ENTRIES`].
    pub fn submit(&mut self, name: impl Into<String>, score: u32) -> Option<usize> {
        let rank = self
            .entries
            .iter()
            .position(|existing| score > existing.score)
            .unwrap_or(self.entries.len());
        if rank >= MAX_ENTRIES {
            return None;
        }
        self.entries.insert(
            rank,
            ScoreEntry {
                name: name.into(),
                score,
            },
        );
        self.entries.truncate(MAX_ENTRIES);
        self.save();
        Some(rank)
    }

    /// Best-to-worst view of the recorded scores.
    pub fn entries(&self) -> &[ScoreEntry] {
        &self.entries
    }

    fn save(&self) {
        let file = LeaderboardFile {
            entries: self.entries.clone(),
        };
        let result = ron::ser::to_string_pretty(&file, ron::ser::PrettyConfig::default())
            .map_err(|error| error.to_string())
            .and_then(|text| fs::write(&self.path, text).map_err(|error| error.to_string()));
        if let Err(error) = result {
            // Losing one save is annoying but must never crash the game.
            error!(
                "could not save leaderboard to {}: {error}",
                self.path.display()
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board() -> Leaderboard {
        // A path inside a temp dir that we never actually create files in for
        // ranking-logic tests; `save` failures are logged, not propagated.
        Leaderboard {
            entries: Vec::new(),
            path: std::env::temp_dir().join("bsn-test-leaderboard.ron"),
        }
    }

    #[test]
    fn submit_orders_scores_descending() {
        let mut b = board();
        b.submit("a", 10);
        b.submit("b", 30);
        b.submit("c", 20);
        let scores: Vec<u32> = b.entries().iter().map(|e| e.score).collect();
        assert_eq!(scores, vec![30, 20, 10]);
    }

    #[test]
    fn submit_reports_rank_and_caps_length() {
        let mut b = board();
        for i in 0..MAX_ENTRIES as u32 {
            b.submit("filler", (i + 1) * 100);
        }
        assert_eq!(b.submit("top", 5000), Some(0));
        assert_eq!(b.entries().len(), MAX_ENTRIES);
        assert_eq!(b.submit("too-low", 1), None);
    }
}
