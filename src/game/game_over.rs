//! Game-over flow: the observer that reacts to [`GameOver`], the overlay
//! scene, and the keyboard-driven name entry that feeds the leaderboard.

use crate::core::states::{AppScreen, GamePhase};
use crate::core::theme;
use crate::game::events::GameOver;
use crate::game::resources::Score;
use crate::persistence::Leaderboard;
use crate::screens::LastSubmittedRank;
use crate::ui::widgets;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

/// Longest accepted player name, in characters.
const MAX_NAME_LEN: usize = 12;

/// The name being typed on the game-over overlay.
#[derive(Resource, Debug, Default)]
pub struct NameEntry(pub String);

/// Marker for the text element that mirrors [`NameEntry`].
#[derive(Component, Debug, Default, Clone)]
pub struct NameInputText;

/// Observer for [`GameOver`]. Runs immediately at the next command flush
/// after `commands.trigger(...)` — no polling, no frame of lag.
pub fn on_game_over(game_over: On<GameOver>, mut next_phase: ResMut<NextState<GamePhase>>) {
    info!(
        "run ended ({:?}) with score {}",
        game_over.cause, game_over.score
    );
    next_phase.set(GamePhase::GameOver);
}

/// Builds the overlay and arms the name entry. Draining the `KeyboardInput`
/// buffer here keeps the last gameplay keystrokes (WASD!) from leaking into
/// the name field.
pub fn enter_game_over(
    mut commands: Commands,
    score: Res<Score>,
    mut entry: ResMut<NameEntry>,
    mut keyboard: ResMut<Messages<KeyboardInput>>,
) {
    entry.0.clear();
    keyboard.clear();
    commands.spawn_scene(game_over_scene(score.0)).insert((
        Name::new("Game-over overlay"),
        DespawnOnExit(GamePhase::GameOver),
    ));
}

fn game_over_scene(score: u32) -> impl Scene {
    let score_line = format!("SCORE {score}");
    bsn! {
        widgets::screen_root()
        BackgroundColor(theme::OVERLAY_BACKDROP)
        Children [
            ( widgets::heading("GAME OVER") ),
            (
                Text({score_line})
                TextFont { font_size: px(theme::FONT_SIZE_BODY) }
                TextColor(theme::TEXT_ACCENT)
            ),
            ( widgets::spacer(18.0) ),
            ( widgets::hint("type your name") ),
            (
                Node {
                    width: px(280),
                    height: px(52),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(px(8)),
                }
                BackgroundColor(theme::BUTTON_NORMAL)
                Children [(
                    Text("_")
                    NameInputText
                    TextFont { font_size: px(theme::FONT_SIZE_BUTTON) }
                    TextColor(theme::TEXT_PRIMARY)
                )]
            ),
            ( widgets::spacer(10.0) ),
            ( widgets::hint("Enter - save to ranking | Esc - skip") ),
        ]
    }
}

/// Consumes raw [`KeyboardInput`] messages while the overlay is up.
///
/// Gameplay reads `ButtonInput<KeyCode>` (layout-independent physical keys),
/// but *text* must come from the logical [`Key`] so the player gets the
/// characters their layout actually produces.
pub fn read_name_input(
    mut inputs: MessageReader<KeyboardInput>,
    mut entry: ResMut<NameEntry>,
    mut leaderboard: ResMut<Leaderboard>,
    score: Res<Score>,
    mut last_rank: ResMut<LastSubmittedRank>,
    mut next_screen: ResMut<NextState<AppScreen>>,
) {
    for input in inputs.read() {
        if !input.state.is_pressed() {
            continue;
        }
        match &input.logical_key {
            Key::Enter => {
                let name = entry.0.trim();
                if !name.is_empty() {
                    last_rank.0 = leaderboard.submit(name, score.0);
                    next_screen.set(AppScreen::Ranking);
                }
            }
            Key::Escape => {
                next_screen.set(AppScreen::Menu);
            }
            Key::Backspace => {
                entry.0.pop();
            }
            Key::Space if !entry.0.is_empty() && entry.0.chars().count() < MAX_NAME_LEN => {
                entry.0.push(' ');
            }
            Key::Character(typed) => {
                for character in typed.chars() {
                    if character.is_alphanumeric() && entry.0.chars().count() < MAX_NAME_LEN {
                        entry.0.push(character);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Mirrors [`NameEntry`] into the overlay's input field, with a caret.
/// Registered with `run_if(resource_changed::<NameEntry>)`.
pub fn sync_name_display(entry: Res<NameEntry>, mut text: Single<&mut Text, With<NameInputText>>) {
    text.0 = if entry.0.is_empty() {
        "_".to_owned()
    } else {
        format!("{}_", entry.0)
    };
}
