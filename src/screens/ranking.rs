//! Ranking (leaderboard) screen.
//!
//! Unlike the static menu, this scene is built *from runtime data*: the rows
//! are a `Vec<Box<dyn Scene>>` computed from the [`Leaderboard`] resource and
//! spliced into the `bsn!` block with a `{rows}` expression — `Vec<impl Scene>`
//! implements `SceneList`, so it slots straight into a `Children [...]` list.

use crate::core::states::AppScreen;
use crate::core::theme;
use crate::persistence::{Leaderboard, ScoreEntry};
use crate::ui::widgets;
use bevy::prelude::*;

/// Rank of the most recently submitted score, used to highlight the player's
/// fresh entry. Written by the game-over flow, cleared when leaving this
/// screen so a later visit from the menu shows no highlight.
#[derive(Resource, Debug, Default)]
pub struct LastSubmittedRank(pub Option<usize>);

pub struct RankingPlugin;

impl Plugin for RankingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LastSubmittedRank>()
            .add_systems(OnEnter(AppScreen::Ranking), spawn_ranking)
            .add_systems(OnExit(AppScreen::Ranking), clear_highlight)
            .add_systems(
                Update,
                back_to_menu_on_escape.run_if(in_state(AppScreen::Ranking)),
            );
    }
}

fn spawn_ranking(
    mut commands: Commands,
    leaderboard: Res<Leaderboard>,
    highlight: Res<LastSubmittedRank>,
) {
    commands
        .spawn_scene(ranking_scene(&leaderboard, highlight.0))
        .insert((
            Name::new("Ranking screen"),
            DespawnOnExit(AppScreen::Ranking),
        ));
}

fn clear_highlight(mut highlight: ResMut<LastSubmittedRank>) {
    highlight.0 = None;
}

fn back_to_menu_on_escape(keys: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<AppScreen>>) {
    if keys.just_pressed(KeyCode::Escape) {
        next.set(AppScreen::Menu);
    }
}

fn ranking_scene(leaderboard: &Leaderboard, highlight: Option<usize>) -> impl Scene {
    // Boxing lets the "empty" hint and real rows coexist in one SceneList.
    let rows: Vec<Box<dyn Scene>> = if leaderboard.entries().is_empty() {
        vec![Box::new(widgets::hint("No scores yet - go play a round!"))]
    } else {
        leaderboard
            .entries()
            .iter()
            .enumerate()
            .map(|(rank, entry)| {
                Box::new(ranking_row(rank, entry, highlight == Some(rank))) as Box<dyn Scene>
            })
            .collect()
    };

    bsn! {
        widgets::screen_root()
        Children [
            ( widgets::heading("RANKING") ),
            ( widgets::spacer(8.0) ),
            (
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    row_gap: px(6),
                }
                Children [ {rows} ]
            ),
            ( widgets::spacer(16.0) ),
            (
                widgets::menu_button("Back")
                on(|_: On<Pointer<Press>>, mut next: ResMut<NextState<AppScreen>>| {
                    next.set(AppScreen::Menu);
                })
            ),
            ( widgets::hint("Esc - back to menu") ),
        ]
    }
}

fn ranking_row(rank: usize, entry: &ScoreEntry, is_new: bool) -> impl Scene {
    let rank_text = format!("{:>2}", rank + 1);
    let name = entry.name.clone();
    let score = entry.score.to_string();
    let text_color = if is_new {
        theme::TEXT_ACCENT
    } else {
        theme::TEXT_PRIMARY
    };
    let row_background = if is_new {
        theme::HIGHLIGHT_ROW
    } else {
        Color::NONE
    };

    bsn! {
        Node {
            width: px(420),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            column_gap: px(18),
            padding: UiRect::axes(px(14), px(4)),
            border_radius: BorderRadius::all(px(6)),
        }
        BackgroundColor({row_background})
        Children [
            (
                Text({rank_text})
                TextFont { font_size: px(theme::FONT_SIZE_BODY) }
                TextColor(theme::TEXT_MUTED)
            ),
            (
                Node { flex_grow: 1.0 }
                Text({name})
                TextFont { font_size: px(theme::FONT_SIZE_BODY) }
                TextColor({text_color})
            ),
            (
                Text({score})
                TextFont { font_size: px(theme::FONT_SIZE_BODY) }
                TextColor({text_color})
            ),
        ]
    }
}
