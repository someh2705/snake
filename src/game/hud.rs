//! In-game HUD: live mass, worm count, and the control hints.

use crate::core::states::AppScreen;
use crate::core::theme;
use crate::game::components::{PlayerControlled, WormBody, WormMass};
use crate::game::resources::Score;
use bevy::prelude::*;

#[derive(Component, Debug, Default, Clone)]
pub struct ScoreText;

#[derive(Component, Debug, Default, Clone)]
pub struct WormCountText;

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
            height: px(56),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            padding: UiRect::horizontal(px(24)),
        }
        Children [
            (
                Text("MASS 10")
                ScoreText
                TextFont { font_size: px(theme::FONT_SIZE_BODY) }
                TextColor(theme::TEXT_ACCENT)
            ),
            (
                Text("WORMS 0")
                WormCountText
                TextFont { font_size: px(theme::FONT_SIZE_SMALL) }
                TextColor(theme::TEXT_MUTED)
            ),
            (
                Text("mouse - steer | SPACE / LMB - boost")
                TextFont { font_size: px(theme::FONT_SIZE_SMALL) }
                TextColor(theme::TEXT_MUTED)
            ),
        ]
    }
}

/// Mirrors the player's mass into the [`Score`] resource (which the HUD,
/// game-over overlay and leaderboard all read). Writes only on change so
/// `resource_changed::<Score>` run conditions stay meaningful.
pub fn sync_score(player: Single<&WormMass, With<PlayerControlled>>, mut score: ResMut<Score>) {
    let mass = player.0 as u32;
    if score.0 != mass {
        score.0 = mass;
    }
}

pub fn update_score_text(score: Res<Score>, mut text: Single<&mut Text, With<ScoreText>>) {
    text.0 = format!("MASS {}", score.0);
}

/// Refreshes the alive-worm counter a couple of times per second.
pub fn update_worm_count(
    time: Res<Time>,
    mut timer: Local<Option<Timer>>,
    worms: Query<(), With<WormBody>>,
    mut text: Single<&mut Text, With<WormCountText>>,
) {
    let timer = timer.get_or_insert_with(|| Timer::from_seconds(0.5, TimerMode::Repeating));
    timer.tick(time.delta());
    if timer.just_finished() {
        text.0 = format!("WORMS {}", worms.iter().count());
    }
}
