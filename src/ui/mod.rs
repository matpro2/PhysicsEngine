//! Display: reads the particle data and draws it.

mod card;
pub mod style;
mod text;

use eframe::egui::{self, CentralPanel, Frame, ScrollArea, Ui, Vec2};
use physics_engine::particles::PARTICLES;

pub struct ParticleApp;

impl eframe::App for ParticleApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let page = Frame::new()
            .fill(style::BACKGROUND)
            .inner_margin(style::PAGE_MARGIN);
        CentralPanel::default().frame(page).show(ui, |ui| {
            // Scrolling is only needed when the window is too small.
            ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, show_grid);
        });
    }
}

fn show_grid(ui: &mut Ui) {
    ui.spacing_mut().item_spacing = Vec2::splat(style::CARD_GAP);

    let available = ui.available_width();
    let per_card = style::CARD_MIN_WIDTH + style::CARD_GAP;
    let columns = (((available + style::CARD_GAP) / per_card) as usize).max(1);
    // Cards widen to fill the row.
    let gaps = style::CARD_GAP * (columns - 1) as f32;
    let width = (available - gaps) / columns as f32;

    for row in PARTICLES.chunks(columns) {
        ui.horizontal(|ui| {
            for particle in row {
                card::show(ui, particle, width);
            }
        });
    }
}

/// Forces the dark theme, whatever the system setting.
pub fn apply_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
}
