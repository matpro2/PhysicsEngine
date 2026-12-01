//! Left panel: the list of sections.

use super::style;
use eframe::egui::{Align, Frame, Layout, Panel, RichText, Stroke, Ui, Vec2};

/// To add a section: add a variant, list it in `ALL`, and fill in the `match`
/// blocks that the compiler then reports as incomplete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Section {
    #[default]
    ElementaryParticles,
}

impl Section {
    const ALL: [Section; 1] = [Section::ElementaryParticles];

    fn label(self) -> &'static str {
        match self {
            Section::ElementaryParticles => "Elementary particles",
        }
    }
}

pub fn show(ui: &mut Ui, selected: &mut Section) {
    let frame = Frame::new()
        .fill(style::NAVIGATION_BACKGROUND)
        .inner_margin(style::PAGE_MARGIN);
    Panel::left("navigation")
        .exact_size(style::NAVIGATION_WIDTH)
        .resizable(false)
        .show_separator_line(false)
        .frame(frame)
        .show(ui, |ui| {
            apply_selection_style(ui);
            // Justified: the highlight of the active entry fills the panel width.
            ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
                for section in Section::ALL {
                    let text = RichText::new(section.label()).size(style::CONTROL_TEXT_SIZE);
                    ui.selectable_value(selected, section, text);
                }
            });
        });
}

/// Shared by the navigation and the filter bar.
pub fn apply_selection_style(ui: &mut Ui) {
    ui.spacing_mut().button_padding = Vec2::from(style::CONTROL_PADDING);
    let visuals = ui.visuals_mut();
    visuals.selection.bg_fill = style::SELECTION_BACKGROUND;
    visuals.selection.stroke = Stroke::new(1.0, style::TEXT);
    visuals.widgets.inactive.fg_stroke.color = style::TEXT_MUTED;
}
