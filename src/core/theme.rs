//! Visual design tokens shared by every screen.
//!
//! Keeping colors and font sizes in one module means a single source of truth
//! for the game's look: screens reference semantic names (`TEXT_MUTED`)
//! instead of repeating raw sRGB values.

use bevy::prelude::*;

// -- World / arena ------------------------------------------------------------

pub const BACKGROUND: Color = Color::srgb(0.05, 0.06, 0.08);
pub const GRID_LINE: Color = Color::srgba(1.0, 1.0, 1.0, 0.04);
/// The "dimension boundary" frame: crossing it teleports to the far side.
pub const WORLD_EDGE: Color = Color::srgba(0.55, 0.35, 0.95, 0.85);

/// Worm body palette, indexed by `WormId % len`.
pub const WORM_COLORS: [Color; 8] = [
    Color::srgb(0.36, 0.89, 0.45),
    Color::srgb(0.95, 0.55, 0.25),
    Color::srgb(0.35, 0.65, 0.95),
    Color::srgb(0.92, 0.40, 0.55),
    Color::srgb(0.85, 0.85, 0.35),
    Color::srgb(0.55, 0.45, 0.95),
    Color::srgb(0.35, 0.85, 0.85),
    Color::srgb(0.90, 0.90, 0.90),
];

pub const FOOD_COLORS: [Color; 3] = [
    Color::srgb(0.55, 0.75, 0.95),
    Color::srgb(0.95, 0.75, 0.45),
    Color::srgb(0.95, 0.45, 0.45),
];

// -- Text ---------------------------------------------------------------------

pub const TEXT_PRIMARY: Color = Color::srgb(0.92, 0.92, 0.92);
pub const TEXT_MUTED: Color = Color::srgb(0.55, 0.58, 0.62);
pub const TEXT_ACCENT: Color = Color::srgb(0.95, 0.78, 0.25);

pub const FONT_SIZE_TITLE: f32 = 64.0;
pub const FONT_SIZE_HEADING: f32 = 40.0;
pub const FONT_SIZE_BUTTON: f32 = 26.0;
pub const FONT_SIZE_BODY: f32 = 22.0;
pub const FONT_SIZE_SMALL: f32 = 16.0;

// -- Buttons & overlays ---------------------------------------------------------

pub const BUTTON_NORMAL: Color = Color::srgb(0.15, 0.17, 0.21);
pub const BUTTON_HOVERED: Color = Color::srgb(0.23, 0.26, 0.31);
pub const BUTTON_PRESSED: Color = Color::srgb(0.28, 0.52, 0.34);
pub const FIELD_BACKGROUND: Color = Color::srgb(0.10, 0.12, 0.15);

pub const OVERLAY_BACKDROP: Color = Color::srgba(0.0, 0.0, 0.0, 0.78);
pub const HIGHLIGHT_ROW: Color = Color::srgba(0.95, 0.78, 0.25, 0.12);
