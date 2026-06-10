//! Main menu screen.
//!
//! The entire screen is one BSN scene. Button behavior is attached
//! declaratively with `on(...)` entity observers — note how each closure is a
//! full Bevy system with access to any system parameter (here
//! `ResMut<NextState<_>>` and `MessageWriter<AppExit>`).

use crate::core::states::AppScreen;
use crate::ui::widgets;
use bevy::prelude::*;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppScreen::Menu), spawn_menu);
    }
}

fn spawn_menu(mut commands: Commands) {
    commands
        .spawn_scene(menu_scene())
        // `DespawnOnExit` is not `Default`, so it cannot appear inside `bsn!`
        // (templates require `Clone + Default`); inserting it on the scene
        // root afterwards is the idiomatic pattern.
        .insert((Name::new("Menu screen"), DespawnOnExit(AppScreen::Menu)));
}

fn menu_scene() -> impl Scene {
    bsn! {
        widgets::screen_root()
        Children [
            ( widgets::title("SNAKE") ),
            ( widgets::hint("a Bevy 0.19 study project, UI built with BSN") ),
            // Note: stick to ASCII in UI strings — the built-in default font
            // is a glyph subset and lacks fancier punctuation.
            ( widgets::spacer(24.0) ),
            (
                widgets::menu_button("Play")
                on(|_: On<Pointer<Press>>, mut next: ResMut<NextState<AppScreen>>| {
                    next.set(AppScreen::InGame);
                })
            ),
            (
                widgets::menu_button("Ranking")
                on(|_: On<Pointer<Press>>, mut next: ResMut<NextState<AppScreen>>| {
                    next.set(AppScreen::Ranking);
                })
            ),
            (
                widgets::menu_button("Quit")
                on(|_: On<Pointer<Press>>, mut exit: MessageWriter<AppExit>| {
                    exit.write(AppExit::Success);
                })
            ),
        ]
    }
}
