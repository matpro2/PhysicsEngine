//! "Elementary particles" section: filters, index and details. The only display
//! file that knows about particles: it converts them for the generic components.

use super::details::{self, DetailRow, DetailsContent};
use super::index;
use super::selection::Selection;
use super::tile::TileContent;
use super::{navigation, style};
use eframe::egui::{CentralPanel, Frame, RichText, ScrollArea, Ui};
use physics_engine::particles::{Particle, ParticleFilter, all_particles};

pub struct ElementaryParticles {
    particles: Vec<Particle>,
    filter: ParticleFilter,
    selection: Selection<Particle>,
}

impl ElementaryParticles {
    pub fn new() -> Self {
        Self {
            particles: all_particles(),
            filter: ParticleFilter::default(),
            selection: Selection::none(),
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        let before = self.selection;
        if let Some(particle) = self.selection.selected()
            && details::show(ui, &details_content(&particle))
        {
            self.selection.close();
        }

        let page = Frame::new()
            .fill(style::BACKGROUND)
            .inner_margin(style::PAGE_MARGIN);
        CentralPanel::default().frame(page).show(ui, |ui| {
            self.show_filters(ui);
            ui.add_space(style::TILE_GAP);
            self.show_index(ui);
        });

        // The panel is drawn before the click is known: draw again to show it.
        if self.selection != before {
            ui.ctx().request_repaint();
        }
    }

    fn show_filters(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            navigation::apply_selection_style(ui);
            for filter in ParticleFilter::ALL {
                let text = RichText::new(filter.label()).size(style::CONTROL_TEXT_SIZE);
                ui.selectable_value(&mut self.filter, filter, text);
            }
        });
        // The panel must not describe a tile that the filter hides.
        let filter = self.filter;
        self.selection.keep_if(|particle| filter.accepts(particle));
    }

    fn show_index(&mut self, ui: &mut Ui) {
        let visible: Vec<_> = self
            .particles
            .iter()
            .copied()
            .filter(|particle| self.filter.accepts(particle))
            .collect();
        let tiles: Vec<_> = visible.iter().map(tile_content).collect();
        let selected = self
            .selection
            .selected()
            .and_then(|selected| visible.iter().position(|p| *p == selected));

        // One scroll position per filter: otherwise a short list could open
        // already scrolled down.
        let clicked = ScrollArea::vertical()
            .id_salt(self.filter.label())
            .auto_shrink(false)
            .show(ui, |ui| index::show(ui, &tiles, selected))
            .inner;
        if let Some(position) = clicked {
            self.selection.toggle(visible[position]);
        }
    }
}

fn tile_content(particle: &Particle) -> TileContent {
    TileContent {
        symbol: particle.symbol().to_string(),
        subscript: subscript(particle),
        name: particle.name().to_string(),
        // Fixed order without labels: mass, electric charge, spin.
        corner_lines: vec![
            particle.species().mass.rounded_label(),
            particle.electric_charge_fraction(),
            particle.spin_label(),
        ],
        accent: style::accent(particle.species().particle_type),
    }
}

fn details_content(particle: &Particle) -> DetailsContent {
    DetailsContent {
        symbol: particle.symbol().to_string(),
        subscript: subscript(particle),
        name: particle.name().to_string(),
        classification: particle.classification_label(),
        accent: style::accent(particle.species().particle_type),
        rows: detail_rows(particle),
        note: particle.species().note.map(str::to_string),
    }
}

fn subscript(particle: &Particle) -> Option<String> {
    particle.species().symbol_subscript.map(str::to_string)
}

fn detail_rows(particle: &Particle) -> Vec<DetailRow> {
    let species = particle.species();
    let mass_lines = particle
        .mass_lines()
        .into_iter()
        .filter(|line| !line.is_empty())
        .collect();
    let t3_label = format!("Weak isospin T₃ {}", particle.chirality_label());

    vec![
        row("Generation", particle.generation_label()),
        row("Electric charge (Q)", particle.electric_charge_label()),
        row("Spin", particle.spin_label()),
        DetailRow {
            label: species.mass.label().to_string(),
            lines: mass_lines,
        },
        row(
            "Charge conjugation",
            species.charge_conjugation.label().to_string(),
        ),
        row("Baryon number", particle.baryon_number_label()),
        row("Lepton number", particle.lepton_number_label()),
        row(t3_label.trim_end(), particle.weak_isospin_t3_label()),
        row(
            "SU(3) color representation",
            particle.color().label().to_string(),
        ),
    ]
}

fn row(label: &str, value: String) -> DetailRow {
    DetailRow {
        label: label.to_string(),
        lines: vec![value],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn details_of(name: &str) -> DetailsContent {
        let particle = all_particles()
            .into_iter()
            .find(|particle| particle.name() == name)
            .unwrap_or_else(|| panic!("missing particle: {name}"));
        details_content(&particle)
    }

    fn labels(content: &DetailsContent) -> Vec<&str> {
        content.rows.iter().map(|row| row.label.as_str()).collect()
    }

    #[test]
    fn every_particle_has_complete_details() {
        for particle in all_particles() {
            let content = details_content(&particle);
            assert_eq!(content.rows.len(), 9, "{}", content.name);
            assert!(!content.symbol.is_empty());
            assert!(!content.classification.is_empty());
            for row in &content.rows {
                assert!(!row.label.is_empty(), "{}", content.name);
                assert!(!row.lines.is_empty(), "{}", content.name);
                assert!(row.lines.iter().all(|line| !line.is_empty()));
            }
        }
    }

    #[test]
    fn rows_of_an_electron() {
        assert_eq!(
            labels(&details_of("Electron")),
            [
                "Generation",
                "Electric charge (Q)",
                "Spin",
                "Mass",
                "Charge conjugation",
                "Baryon number",
                "Lepton number",
                "Weak isospin T₃ (left-handed)",
                "SU(3) color representation",
            ]
        );
    }

    #[test]
    fn t3_label_depends_on_the_particle() {
        let t3_label = |name| details_of(name).rows.swap_remove(7).label;
        assert_eq!(t3_label("Positron"), "Weak isospin T₃ (right-handed)");
        assert_eq!(t3_label("Photon"), "Weak isospin T₃");
    }

    #[test]
    fn color_representation_row() {
        for (name, symbol) in [
            ("Up quark", "3"),
            ("Up antiquark", "3\u{304}"),
            ("Gluon", "8"),
            ("Electron", "1"),
            ("Higgs boson", "1"),
        ] {
            let row = details_of(name).rows.pop().expect("rows exist");
            assert_eq!(row.label, "SU(3) color representation");
            assert_eq!(row.lines, [symbol], "{name}");
        }
    }

    #[test]
    fn cpt_assumption_is_in_the_details() {
        let mass_of = |name| details_of(name).rows.swap_remove(3);
        let neutrino = mass_of("Electron neutrino");
        assert_eq!(neutrino.label, "ν\u{304} MASS (electron based)");
        assert_eq!(neutrino.lines[1], "assumption: CPT symmetry");
        assert_eq!(mass_of("Electron antineutrino").lines.len(), 1);
    }

    #[test]
    fn only_the_higgs_boson_has_a_note() {
        for particle in all_particles() {
            let content = details_content(&particle);
            assert_eq!(content.name == "Higgs boson", content.note.is_some());
        }
    }

    #[test]
    fn tiles_and_details_show_the_same_identity() {
        for particle in all_particles() {
            let tile = tile_content(&particle);
            let details = details_content(&particle);
            assert_eq!(tile.symbol, details.symbol);
            assert_eq!(tile.subscript, details.subscript);
            assert_eq!(tile.name, details.name);
        }
    }

    fn corner_of(name: &str) -> Vec<String> {
        all_particles()
            .iter()
            .find(|particle| particle.name() == name)
            .map(|particle| tile_content(particle).corner_lines)
            .unwrap_or_else(|| panic!("missing particle: {name}"))
    }

    #[test]
    fn every_tile_has_its_three_values() {
        let particles = all_particles();
        assert_eq!(particles.len(), 30);
        for particle in &particles {
            let lines = tile_content(particle).corner_lines;
            assert_eq!(lines.len(), 3, "{}", particle.name());
            assert!(lines.iter().all(|line| !line.is_empty()));
        }
    }

    #[test]
    fn tile_values_are_in_the_expected_order() {
        assert_eq!(corner_of("Up quark"), ["≈2.16 MeV/c²", "+2/3", "1/2"]);
        assert_eq!(corner_of("Electron"), ["≈0.5110 MeV/c²", "−1", "1/2"]);
        assert_eq!(corner_of("Tau neutrino"), ["<18.2 MeV/c²", "0", "1/2"]);
        assert_eq!(corner_of("Photon"), ["0", "0", "1"]);
        assert_eq!(corner_of("Higgs boson"), ["≈125.1 GeV/c²", "0", "0"]);
    }

    #[test]
    fn charge_sign_is_opposite_on_antiparticle_tiles() {
        for pair in all_particles().windows(2) {
            if !pair[1].is_anti() {
                continue;
            }
            let [mass, charge, spin] =
                [0, 1, 2].map(|i| tile_content(&pair[0]).corner_lines[i].clone());
            let opposite = match charge.chars().next() {
                Some('+') => charge.replace('+', "−"),
                Some('−') => charge.replace('−', "+"),
                _ => charge,
            };
            assert_eq!(tile_content(&pair[1]).corner_lines, [mass, opposite, spin]);
        }
        assert_eq!(corner_of("Down antiquark")[1], "+1/3");
        assert_eq!(corner_of("Positron")[1], "+1");
        assert_eq!(corner_of("W⁻ boson")[1], "−1");
    }
}
