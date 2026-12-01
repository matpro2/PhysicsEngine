//! Colors, sizes and spacing of the user interface.

use eframe::egui::Color32;
use physics_engine::particles::ParticleType;

pub const WINDOW_SIZE: [f32; 2] = [1400.0, 900.0];

pub const BACKGROUND: Color32 = Color32::from_rgb(14, 16, 23);
pub const NAVIGATION_BACKGROUND: Color32 = Color32::from_rgb(19, 21, 30);
pub const SELECTION_BACKGROUND: Color32 = Color32::from_rgb(44, 50, 70);
pub const CARD_BACKGROUND: Color32 = Color32::from_rgb(24, 27, 38);
pub const TEXT: Color32 = Color32::from_rgb(232, 235, 242);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(148, 155, 172);

pub const NAVIGATION_WIDTH: f32 = 160.0;
pub const CONTROL_PADDING: [f32; 2] = [8.0, 5.0];
pub const CONTROL_TEXT_SIZE: f32 = 13.0;
pub const SCROLL_BAR_SPACE: f32 = 12.0;

pub const PAGE_MARGIN: i8 = 10;
pub const CARD_GAP: f32 = 8.0;

pub const CARD_MIN_WIDTH: f32 = 190.0;
pub const CARD_HEIGHT: f32 = 296.0;
pub const CARD_PADDING: f32 = 12.0;
pub const CARD_RADIUS: u8 = 12;
pub const CARD_BORDER_WIDTH: f32 = 1.5;

pub const SYMBOL_SIZE: f32 = 36.0;
pub const SUBSCRIPT_SIZE: f32 = 18.0;
pub const NAME_SIZE: f32 = 15.0;
pub const ROW_SIZE: f32 = 12.0;

// Ratios relative to the text size.
pub const SUPERSCRIPT_RATIO: f32 = 0.7;
pub const OVERBAR_OFFSET_RATIO: f32 = 0.27;
/// For letters that rise above the others (b, d, t).
pub const OVERBAR_OFFSET_TALL_RATIO: f32 = 0.06;
pub const OVERBAR_WIDTH_RATIO: f32 = 0.055;
pub const OVERBAR_MIN_WIDTH: f32 = 1.0;

pub const SYMBOL_LINE_HEIGHT: f32 = 41.0;
pub const NAME_LINE_HEIGHT: f32 = 19.0;
pub const CLASSIFICATION_LINE_HEIGHT: f32 = 19.0;
pub const ROW_LINE_HEIGHT: f32 = 16.0;

pub fn accent(particle_type: ParticleType) -> Color32 {
    match particle_type {
        ParticleType::Quark => Color32::from_rgb(176, 132, 255),
        ParticleType::Lepton => Color32::from_rgb(88, 214, 141),
        ParticleType::GaugeBoson => Color32::from_rgb(255, 138, 101),
        ParticleType::ScalarBoson => Color32::from_rgb(255, 213, 79),
    }
}
