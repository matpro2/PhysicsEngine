//! "Elementary particles" section: filter bar and grid of cards.

use super::{card, navigation, style};
use eframe::egui::{RichText, ScrollArea, Ui, Vec2};
use physics_engine::particles::{Particle, ParticleFilter, all_particles};

pub struct ElementaryParticles {
    particles: Vec<Particle>,
    filter: ParticleFilter,
}

impl ElementaryParticles {
    pub fn new() -> Self {
        Self {
            particles: all_particles(),
            filter: ParticleFilter::default(),
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        self.show_filters(ui);
        ui.add_space(style::CARD_GAP);
        // One scroll position per filter: otherwise a short list could open
        // already scrolled down.
        ScrollArea::vertical()
            .id_salt(self.filter.label())
            .auto_shrink(false)
            .show(ui, |ui| self.show_grid(ui));
    }

    fn show_filters(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            navigation::apply_selection_style(ui);
            for filter in ParticleFilter::ALL {
                let text = RichText::new(filter.label()).size(style::CONTROL_TEXT_SIZE);
                ui.selectable_value(&mut self.filter, filter, text);
            }
        });
    }

    fn show_grid(&self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing = Vec2::splat(style::CARD_GAP);

        // Keep the scroll bar off the last column.
        let available = ui.available_width() - style::SCROLL_BAR_SPACE;
        let per_card = style::CARD_MIN_WIDTH + style::CARD_GAP;
        let columns = (((available + style::CARD_GAP) / per_card) as usize).max(1);
        // Cards widen to fill the row.
        let gaps = style::CARD_GAP * (columns - 1) as f32;
        let width = (available - gaps) / columns as f32;

        let visible: Vec<_> = self
            .particles
            .iter()
            .filter(|particle| self.filter.accepts(particle))
            .collect();
        for row in visible.chunks(columns) {
            ui.horizontal(|ui| {
                for particle in row {
                    card::show(ui, particle, width);
                }
            });
        }
    }
}
