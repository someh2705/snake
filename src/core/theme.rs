//! Visual design tokens shared by every screen.
//!
//! Keeping colors and font sizes in one module means a single source of truth
//! for the game's look: screens reference semantic names (`TEXT_MUTED`)
//! instead of repeating raw sRGB values.

use bevy::prelude::*;

// -- World / board ----------------------------------------------------------

pub const BACKGROUND: Color = Color::srgb(0.06, 0.07, 0.09);
pub const BOARD: Color = Color::srgb(0.11, 0.13, 0.16);
pub const SNAKE_HEAD: Color = Color::srgb(0.36, 0.89, 0.45);
pub const SNAKE_BODY: Color = Color::srgb(0.22, 0.66, 0.33);
pub const FOOD: Color = Color::srgb(0.92, 0.34, 0.30);

// -- Text -------------------------------------------------------------------

pub const TEXT_PRIMARY: Color = Color::srgb(0.92, 0.92, 0.92);
pub const TEXT_MUTED: Color = Color::srgb(0.55, 0.58, 0.62);
pub const TEXT_ACCENT: Color = Color::srgb(0.95, 0.78, 0.25);

pub const FONT_SIZE_TITLE: f32 = 64.0;
pub const FONT_SIZE_HEADING: f32 = 40.0;
pub const FONT_SIZE_BUTTON: f32 = 26.0;
pub const FONT_SIZE_BODY: f32 = 22.0;
pub const FONT_SIZE_SMALL: f32 = 16.0;

// -- Buttons & overlays -----------------------------------------------------

pub const BUTTON_NORMAL: Color = Color::srgb(0.15, 0.17, 0.21);
pub const BUTTON_HOVERED: Color = Color::srgb(0.23, 0.26, 0.31);
pub const BUTTON_PRESSED: Color = Color::srgb(0.28, 0.52, 0.34);

pub const OVERLAY_BACKDROP: Color = Color::srgba(0.0, 0.0, 0.0, 0.78);
pub const HIGHLIGHT_ROW: Color = Color::srgba(0.95, 0.78, 0.25, 0.12);
