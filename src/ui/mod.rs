//! Shared UI building blocks.
//!
//! [`widgets`] is a small library of reusable BSN scene functions; this
//! plugin contributes the one piece of *behavior* every screen shares:
//! hover/press feedback for buttons.
//!
//! Button *actions* are attached declaratively per screen with BSN `on(...)`
//! observers (push-based), while the visual feedback below is a classic
//! `Interaction` query system (pull-based). Using both side by side is
//! intentional — they are the two idiomatic Bevy 0.19 ways to react to UI.

pub mod widgets;

use crate::core::theme;
use bevy::prelude::*;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, style_buttons_on_interaction);
    }
}

/// Repaints any button whose [`Interaction`] state changed this frame.
/// The `Changed` filter makes this effectively free while idle.
fn style_buttons_on_interaction(
    mut buttons: Query<(&Interaction, &mut BackgroundColor), (Changed<Interaction>, With<Button>)>,
) {
    for (interaction, mut background) in &mut buttons {
        *background = match interaction {
            Interaction::Pressed => theme::BUTTON_PRESSED.into(),
            Interaction::Hovered => theme::BUTTON_HOVERED.into(),
            Interaction::None => theme::BUTTON_NORMAL.into(),
        };
    }
}
