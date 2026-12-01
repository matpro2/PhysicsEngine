//! Display: reads the particle data and draws it.

mod card;
mod elementary_particles;
mod navigation;
pub mod style;
mod text;

use eframe::egui::{self, CentralPanel, Frame, Ui};
use elementary_particles::ElementaryParticles;
use navigation::Section;

pub struct ParticleApp {
    section: Section,
    elementary_particles: ElementaryParticles,
}

impl ParticleApp {
    pub fn new() -> Self {
        Self {
            section: Section::default(),
            elementary_particles: ElementaryParticles::new(),
        }
    }
}

impl eframe::App for ParticleApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        navigation::show(ui, &mut self.section);

        let page = Frame::new()
            .fill(style::BACKGROUND)
            .inner_margin(style::PAGE_MARGIN);
        CentralPanel::default()
            .frame(page)
            .show(ui, |ui| match self.section {
                Section::ElementaryParticles => self.elementary_particles.show(ui),
            });
    }
}

/// Forces the dark theme, whatever the system setting.
pub fn apply_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
}
