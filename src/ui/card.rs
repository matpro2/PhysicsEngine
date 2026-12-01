//! One card: the data of one particle.

use super::{style, text};
use eframe::egui::{Align2, Color32, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};
use physics_engine::particles::Particle;

pub fn show(ui: &mut Ui, particle: &Particle, width: f32) {
    // Sense::hover: the card takes its space but does not react to clicks.
    let size = Vec2::new(width, style::CARD_HEIGHT);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter_at(rect);
    let accent = style::accent(particle.species().particle_type);

    painter.rect(
        rect,
        style::CARD_RADIUS,
        style::CARD_BACKGROUND,
        Stroke::new(style::CARD_BORDER_WIDTH, accent),
        StrokeKind::Inside,
    );

    let content = rect.shrink(style::CARD_PADDING);
    let mut y = content.top();

    draw_symbol(&painter, content.left_top(), particle, accent);
    y += style::SYMBOL_LINE_HEIGHT;

    text::draw(
        &painter,
        Pos2::new(content.left(), y),
        Align2::LEFT_TOP,
        particle.name(),
        style::NAME_SIZE,
        style::TEXT,
    );
    y += style::NAME_LINE_HEIGHT;

    text::draw(
        &painter,
        Pos2::new(content.left(), y),
        Align2::LEFT_TOP,
        &particle.classification_label(),
        style::ROW_SIZE,
        accent,
    );
    y += style::CLASSIFICATION_LINE_HEIGHT;

    for (label, value) in rows(particle) {
        draw_row(&painter, content, y, label, &value);
        y += style::ROW_LINE_HEIGHT;
    }
}

fn rows(particle: &Particle) -> Vec<(&'static str, String)> {
    let [mass_first, mass_second, mass_third] = particle.mass_lines();
    let conjugation = particle.species().charge_conjugation.label();
    vec![
        ("Generation", particle.generation_label()),
        ("Electric charge (Q)", particle.electric_charge_label()),
        ("Spin", particle.spin_label()),
        (particle.species().mass.label(), mass_first),
        ("", mass_second),
        ("", mass_third),
        // The value is too long for the same line.
        ("Charge conjugation", String::new()),
        ("", conjugation.to_string()),
        ("Baryon number", particle.baryon_number_label()),
        ("Lepton number", particle.lepton_number_label()),
        // The full label does not fit on one line of the card.
        ("Weak isospin T₃", particle.weak_isospin_t3_label()),
        (particle.chirality_label(), String::new()),
    ]
}

fn draw_symbol(painter: &Painter, position: Pos2, particle: &Particle, accent: Color32) {
    let symbol = text::draw(
        painter,
        position,
        Align2::LEFT_TOP,
        particle.symbol(),
        style::SYMBOL_SIZE,
        accent,
    );
    if let Some(subscript) = particle.species().symbol_subscript {
        text::draw(
            painter,
            symbol.right_bottom(),
            Align2::LEFT_BOTTOM,
            subscript,
            style::SUBSCRIPT_SIZE,
            accent,
        );
    }
}

fn draw_row(painter: &Painter, content: Rect, y: f32, label: &str, value: &str) {
    text::draw(
        painter,
        Pos2::new(content.left(), y),
        Align2::LEFT_TOP,
        label,
        style::ROW_SIZE,
        style::TEXT_MUTED,
    );
    text::draw(
        painter,
        Pos2::new(content.right(), y),
        Align2::RIGHT_TOP,
        value,
        style::ROW_SIZE,
        style::TEXT,
    );
}
