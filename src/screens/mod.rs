//! Non-gameplay screens (main menu, ranking). Each screen is its own plugin
//! that sets up on `OnEnter`, cleans up via `DespawnOnExit`, and gates its
//! systems with `in_state`.

mod menu;
mod ranking;

pub use menu::MenuPlugin;
pub use ranking::{LastSubmittedRank, RankingPlugin};
