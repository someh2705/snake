//! Reusable BSN scene functions ("widgets").
//!
//! Each function returns `impl Scene` and is meant to be *composed inline*
//! inside a larger `bsn!` block, e.g.:
//!
//! ```ignore
//! bsn! {
//!     screen_root()
//!     Children [
//!         ( title("SNAKE") ),
//!         ( menu_button("Play") on(|_: On<Pointer<Press>>| { /* ... */ }) ),
//!     ]
//! }
//! ```
//!
//! Composition merges the widget's templates into the calling entity, so a
//! caller can freely patch extra components (colors, observers, markers) on
//! top of what the widget defines — that is BSN's core superpower.

use crate::core::theme;
use bevy::prelude::*;

/// Full-screen container that stacks its children vertically, centered.
pub fn screen_root() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(12),
        }
    }
}

/// Big screen title.
pub fn title(text: &str) -> impl Scene {
    bsn! {
        Text(text)
        TextFont { font_size: px(theme::FONT_SIZE_TITLE) }
        TextColor(theme::TEXT_PRIMARY)
    }
}

/// Section heading, one step below [`title`].
pub fn heading(text: &str) -> impl Scene {
    bsn! {
        Text(text)
        TextFont { font_size: px(theme::FONT_SIZE_HEADING) }
        TextColor(theme::TEXT_PRIMARY)
    }
}

/// De-emphasized helper text (hints, captions).
pub fn hint(text: &str) -> impl Scene {
    bsn! {
        Text(text)
        TextFont { font_size: px(theme::FONT_SIZE_SMALL) }
        TextColor(theme::TEXT_MUTED)
    }
}

/// Fixed-height invisible spacer for vertical rhythm.
pub fn spacer(height: f32) -> impl Scene {
    bsn! {
        Node { height: px(height) }
    }
}

/// Standard menu button. Attach behavior at the call site with `on(...)`;
/// hover/press colors are handled centrally by `UiPlugin`.
pub fn menu_button(text: &str) -> impl Scene {
    bsn! {
        Button
        Node {
            width: px(240),
            height: px(58),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(10)),
        }
        BackgroundColor(theme::BUTTON_NORMAL)
        Children [(
            Text(text)
            TextFont { font_size: px(theme::FONT_SIZE_BUTTON) }
            TextColor(theme::TEXT_PRIMARY)
        )]
    }
}
