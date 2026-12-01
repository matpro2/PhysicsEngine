//! Display: reads the particle data and draws it.

mod details;
mod elementary_particles;
mod index;
mod navigation;
mod selection;
pub mod style;
mod text;
mod tile;

use eframe::egui::{self, Ui};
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
        match self.section {
            Section::ElementaryParticles => self.elementary_particles.show(ui),
        }
    }
}

/// Forces the dark theme, whatever the system setting.
pub fn apply_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
}
