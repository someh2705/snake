//! Main menu screen: solo play, hosting, joining (with an inline address
//! field), ranking and quit.

use crate::core::session::{DEFAULT_PORT, SessionMode};
use crate::core::states::AppScreen;
use crate::core::theme;
use crate::ui::widgets;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use std::net::SocketAddr;

/// The address typed into the join field.
#[derive(Resource, Debug, Clone)]
pub struct JoinAddress(pub String);

impl Default for JoinAddress {
    fn default() -> Self {
        Self("127.0.0.1".to_owned())
    }
}

impl JoinAddress {
    /// Parses the field, defaulting the port when omitted.
    pub fn parse(&self) -> Result<SocketAddr, std::net::AddrParseError> {
        let text = self.0.trim();
        if text.contains(':') {
            text.parse()
        } else {
            format!("{text}:{DEFAULT_PORT}").parse()
        }
    }
}

/// Marker for the address field's text.
#[derive(Component, Debug, Default, Clone)]
pub struct AddressText;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<JoinAddress>()
            .add_systems(OnEnter(AppScreen::Menu), spawn_menu)
            .add_systems(
                Update,
                (type_join_address, sync_address_display)
                    .chain()
                    .run_if(in_state(AppScreen::Menu)),
            );
    }
}

fn spawn_menu(mut commands: Commands) {
    commands
        .spawn_scene(menu_scene())
        .insert((Name::new("Menu screen"), DespawnOnExit(AppScreen::Menu)));
}

fn menu_scene() -> impl Scene {
    bsn! {
        widgets::screen_root()
        Children [
            ( widgets::title("WORM ARENA") ),
            ( widgets::hint("a Bevy 0.19 study project - BSN UI, slither rules, LAN play") ),
            ( widgets::spacer(20.0) ),
            (
                widgets::menu_button("Play Solo")
                on(|_: On<Pointer<Press>>,
                    mut mode: ResMut<SessionMode>,
                    mut next: ResMut<NextState<AppScreen>>| {
                    *mode = SessionMode::Solo;
                    next.set(AppScreen::InGame);
                })
            ),
            (
                widgets::menu_button("Host Game")
                on(|_: On<Pointer<Press>>,
                    mut mode: ResMut<SessionMode>,
                    mut next: ResMut<NextState<AppScreen>>| {
                    *mode = SessionMode::Host;
                    next.set(AppScreen::InGame);
                })
            ),
            // Join row: address field (type ip[:port]) + the join button.
            (
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(10),
                }
                Children [
                    (
                        Node {
                            width: px(230),
                            height: px(46),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border_radius: BorderRadius::all(px(8)),
                        }
                        BackgroundColor(theme::FIELD_BACKGROUND)
                        Children [(
                            Text("127.0.0.1")
                            AddressText
                            TextFont { font_size: px(theme::FONT_SIZE_SMALL) }
                            TextColor(theme::TEXT_PRIMARY)
                        )]
                    ),
                    (
                        widgets::menu_button("Join")
                        Node { width: px(120), height: px(46) }
                        on(|_: On<Pointer<Press>>,
                            address: Res<JoinAddress>,
                            mut mode: ResMut<SessionMode>,
                            mut next: ResMut<NextState<AppScreen>>| {
                            match address.parse() {
                                Ok(server_addr) => {
                                    *mode = SessionMode::Client { server_addr };
                                    next.set(AppScreen::InGame);
                                }
                                Err(error) => {
                                    warn!("invalid join address {:?}: {error}", address.0);
                                }
                            }
                        })
                    ),
                ]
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
            ( widgets::spacer(6.0) ),
            ( widgets::hint("type into the field to change the join address") ),
        ]
    }
}

/// Captures keystrokes into [`JoinAddress`] while the menu is open.
fn type_join_address(mut inputs: MessageReader<KeyboardInput>, mut address: ResMut<JoinAddress>) {
    for input in inputs.read() {
        if !input.state.is_pressed() {
            continue;
        }
        match &input.logical_key {
            Key::Backspace => {
                address.0.pop();
            }
            Key::Character(typed) => {
                for character in typed.chars() {
                    let valid = character.is_ascii_digit() || character == '.' || character == ':';
                    if valid && address.0.len() < 21 {
                        address.0.push(character);
                    }
                }
            }
            _ => {}
        }
    }
}

fn sync_address_display(address: Res<JoinAddress>, mut text: Single<&mut Text, With<AddressText>>) {
    if address.is_changed() {
        text.0 = address.0.clone();
    }
}
