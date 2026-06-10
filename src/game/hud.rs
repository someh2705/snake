//! In-game HUD: a top bar with the live score and the control hints.

use crate::core::states::AppScreen;
use crate::core::theme;
use bevy::prelude::*;

/// Marker for the score text so `update_score_text` can find it.
/// `Clone + Default` makes it usable directly inside `bsn!`.
#[derive(Component, Debug, Default, Clone)]
pub struct ScoreText;

pub fn spawn_hud(mut commands: Commands) {
    commands
        .spawn_scene(hud_scene())
        .insert((Name::new("HUD"), DespawnOnExit(AppScreen::InGame)));
}

fn hud_scene() -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            top: px(0),
            left: px(0),
            width: percent(100),
            height: px(64),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            padding: UiRect::horizontal(px(24)),
        }
        Children [
            (
                Text("SCORE 0")
                ScoreText
                TextFont { font_size: px(theme::FONT_SIZE_BODY) }
                TextColor(theme::TEXT_ACCENT)
            ),
            (
                Text("WASD / arrows - steer")
                TextFont { font_size: px(theme::FONT_SIZE_SMALL) }
                TextColor(theme::TEXT_MUTED)
            ),
        ]
    }
}

/// Rewrites the score label. Gated with `resource_changed::<Score>` at the
/// registration site, so it does no work on frames where nothing happened.
pub fn update_score_text(
    score: Res<crate::game::resources::Score>,
    mut text: Single<&mut Text, With<ScoreText>>,
) {
    text.0 = format!("SCORE {}", score.0);
}
