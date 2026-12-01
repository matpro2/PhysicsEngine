//! Colors, sizes and spacing of the user interface.

use eframe::egui::Color32;
use physics_engine::particles::ParticleType;

pub const WINDOW_SIZE: [f32; 2] = [1400.0, 900.0];

pub const BACKGROUND: Color32 = Color32::from_rgb(14, 16, 23);
/// Background of the navigation and details panels.
pub const PANEL_BACKGROUND: Color32 = Color32::from_rgb(19, 21, 30);
pub const SELECTION_BACKGROUND: Color32 = Color32::from_rgb(44, 50, 70);
pub const TILE_BACKGROUND: Color32 = Color32::from_rgb(24, 27, 38);
pub const TILE_HOVER_BACKGROUND: Color32 = Color32::from_rgb(38, 43, 60);
pub const TEXT: Color32 = Color32::from_rgb(232, 235, 242);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(148, 155, 172);

pub const PAGE_MARGIN: i8 = 10;
pub const NAVIGATION_WIDTH: f32 = 160.0;
pub const CONTROL_PADDING: [f32; 2] = [8.0, 5.0];
pub const CONTROL_TEXT_SIZE: f32 = 13.0;
pub const SCROLL_BAR_SPACE: f32 = 12.0;

pub const TILE_SIZE: f32 = 148.0;
pub const TILE_GAP: f32 = 8.0;
pub const TILE_PADDING: f32 = 9.0;
pub const TILE_RADIUS: u8 = 10;
pub const TILE_BORDER_WIDTH: f32 = 1.5;
pub const TILE_SELECTED_BORDER_WIDTH: f32 = 3.0;
/// Opacity of the accent color over a selected tile.
pub const TILE_SELECTED_TINT: f32 = 0.18;
pub const TILE_CORNER_SIZE: f32 = 11.0;
pub const TILE_CORNER_LINE_HEIGHT: f32 = 14.0;
pub const TILE_SYMBOL_SIZE: f32 = 44.0;
pub const TILE_SYMBOL_TOP: f32 = 50.0;
pub const TILE_NAME_SIZE: f32 = 12.0;
pub const TILE_NAME_TOP: f32 = 110.0;

pub const DETAILS_WIDTH: f32 = 380.0;
pub const DETAILS_MARGIN: i8 = 16;
pub const DETAILS_SYMBOL_SIZE: f32 = 64.0;
pub const DETAILS_NAME_SIZE: f32 = 22.0;
pub const DETAILS_TEXT_SIZE: f32 = 13.0;
pub const DETAILS_LINE_HEIGHT: f32 = 20.0;
pub const DETAILS_ROW_GAP: f32 = 8.0;
pub const DETAILS_SECTION_GAP: f32 = 12.0;
/// Smallest space between a label and its value on the same line.
pub const DETAILS_COLUMN_GAP: f32 = 12.0;
pub const CLOSE_BUTTON_SIZE: f32 = 20.0;

// Ratios relative to the text size.
pub const SUBSCRIPT_RATIO: f32 = 0.5;
pub const SUPERSCRIPT_RATIO: f32 = 0.7;
pub const OVERBAR_OFFSET_RATIO: f32 = 0.27;
/// For letters that rise above the others (b, d, t).
pub const OVERBAR_OFFSET_TALL_RATIO: f32 = 0.06;
pub const OVERBAR_WIDTH_RATIO: f32 = 0.055;
pub const OVERBAR_MIN_WIDTH: f32 = 1.0;

pub fn accent(particle_type: ParticleType) -> Color32 {
    match particle_type {
        ParticleType::Quark => Color32::from_rgb(176, 132, 255),
        ParticleType::Lepton => Color32::from_rgb(88, 214, 141),
        ParticleType::GaugeBoson => Color32::from_rgb(255, 138, 101),
        ParticleType::ScalarParticle => Color32::from_rgb(255, 213, 79),
    }
}
