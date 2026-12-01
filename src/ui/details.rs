//! Right panel with the full data of one object. Knows nothing about particles.

use super::text::{self, TextBlock};
use super::{navigation, style};
use eframe::egui::{
    Align, Button, Color32, Frame, Layout, Panel, Pos2, RichText, ScrollArea, Sense, Ui, Vec2,
};

pub struct DetailsContent {
    pub symbol: String,
    pub subscript: Option<String>,
    pub name: String,
    pub classification: String,
    pub accent: Color32,
    pub rows: Vec<DetailRow>,
    pub note: Option<String>,
}

pub struct DetailRow {
    pub label: String,
    /// Values shown on the right, one per line.
    pub lines: Vec<String>,
}

/// Returns true if the close button was clicked.
pub fn show(ui: &mut Ui, content: &DetailsContent) -> bool {
    let frame = Frame::new()
        .fill(style::PANEL_BACKGROUND)
        .inner_margin(style::DETAILS_MARGIN);
    Panel::right("details")
        .exact_size(style::DETAILS_WIDTH)
        .resizable(false)
        .show_separator_line(false)
        .frame(frame)
        .show(ui, |ui| {
            let is_closed = show_close_button(ui);
            // One scroll position per object.
            ScrollArea::vertical()
                .id_salt(&content.name)
                .auto_shrink(false)
                .show(ui, |ui| show_content(ui, content));
            is_closed
        })
        .inner
}

fn show_close_button(ui: &mut Ui) -> bool {
    ui.with_layout(Layout::top_down(Align::RIGHT), |ui| {
        navigation::apply_selection_style(ui);
        let text = RichText::new("×").size(style::CLOSE_BUTTON_SIZE);
        ui.add(Button::new(text).frame_when_inactive(false))
            .clicked()
    })
    .inner
}

fn show_content(ui: &mut Ui, content: &DetailsContent) {
    ui.spacing_mut().item_spacing.y = style::DETAILS_ROW_GAP;
    let painter = ui.painter().clone();

    let symbol = text::symbol(
        &painter,
        &content.symbol,
        content.subscript.as_deref(),
        style::DETAILS_SYMBOL_SIZE,
        content.accent,
    );
    place(ui, &symbol);
    let name = text::line(
        &painter,
        &content.name,
        style::DETAILS_NAME_SIZE,
        style::TEXT,
    );
    place(ui, &name);
    let classification = text::line(
        &painter,
        &content.classification,
        style::DETAILS_TEXT_SIZE,
        content.accent,
    );
    place(ui, &classification);
    ui.add_space(style::DETAILS_SECTION_GAP);

    for row in &content.rows {
        show_row(ui, row);
    }

    if let Some(note) = &content.note {
        ui.add_space(style::DETAILS_SECTION_GAP);
        let note = text::wrapped(
            &painter,
            note,
            style::DETAILS_TEXT_SIZE,
            style::TEXT_MUTED,
            content_width(ui),
            Align::LEFT,
        );
        place(ui, &note);
    }
}

fn show_row(ui: &mut Ui, row: &DetailRow) {
    let painter = ui.painter().clone();
    let width = content_width(ui);
    let label = text::line(
        &painter,
        &row.label,
        style::DETAILS_TEXT_SIZE,
        style::TEXT_MUTED,
    );
    let values: Vec<_> = row
        .lines
        .iter()
        .map(|value| text::line(&painter, value, style::DETAILS_TEXT_SIZE, style::TEXT))
        .collect();

    // The first value shares the line of the label if there is room for both.
    let first_width = values.first().map_or(0.0, |value| value.size().x);
    let is_shared = label.size().x + style::DETAILS_COLUMN_GAP + first_width <= width;
    let line_count = values.len() + usize::from(!is_shared);
    let height = line_count.max(1) as f32 * style::DETAILS_LINE_HEIGHT;

    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    label.paint(&painter, rect.left_top());
    let mut y = rect.top();
    if !is_shared {
        y += style::DETAILS_LINE_HEIGHT;
    }
    for value in &values {
        let x = rect.right() - value.size().x;
        value.paint(&painter, Pos2::new(x, y));
        y += style::DETAILS_LINE_HEIGHT;
    }
}

/// Allocates the space of a text block and paints it there.
fn place(ui: &mut Ui, block: &TextBlock) {
    let (rect, _) = ui.allocate_exact_size(block.size(), Sense::hover());
    block.paint(ui.painter(), rect.left_top());
}

fn content_width(ui: &Ui) -> f32 {
    ui.available_width() - style::SCROLL_BAR_SPACE
}
