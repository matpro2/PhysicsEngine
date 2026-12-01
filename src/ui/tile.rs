//! One tile of an index: a symbol, a name and a few values. Knows nothing about particles.

use super::{style, text};
use eframe::egui::{
    Align, Color32, CursorIcon, Pos2, Response, Sense, Stroke, StrokeKind, Ui, Vec2,
};

pub struct TileContent {
    pub symbol: String,
    pub subscript: Option<String>,
    pub name: String,
    /// Short values in the top left corner, one per line.
    pub corner_lines: Vec<String>,
    pub accent: Color32,
}

pub fn show(ui: &mut Ui, content: &TileContent, is_selected: bool) -> Response {
    let size = Vec2::splat(style::TILE_SIZE);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let painter = ui.painter_at(rect);

    let fill = if response.hovered() {
        style::TILE_HOVER_BACKGROUND
    } else {
        style::TILE_BACKGROUND
    };
    let border_width = if is_selected {
        style::TILE_SELECTED_BORDER_WIDTH
    } else {
        style::TILE_BORDER_WIDTH
    };
    painter.rect(
        rect,
        style::TILE_RADIUS,
        fill,
        Stroke::new(border_width, content.accent),
        StrokeKind::Inside,
    );
    if is_selected {
        let tint = content.accent.gamma_multiply(style::TILE_SELECTED_TINT);
        painter.rect_filled(rect, style::TILE_RADIUS, tint);
    }

    let mut corner = rect.left_top() + Vec2::splat(style::TILE_PADDING);
    for value in &content.corner_lines {
        text::line(&painter, value, style::TILE_CORNER_SIZE, style::TEXT_MUTED)
            .paint(&painter, corner);
        corner.y += style::TILE_CORNER_LINE_HEIGHT;
    }

    let symbol = text::symbol(
        &painter,
        &content.symbol,
        content.subscript.as_deref(),
        style::TILE_SYMBOL_SIZE,
        content.accent,
    );
    let symbol_position = Pos2::new(
        rect.center().x - symbol.size().x / 2.0,
        rect.top() + style::TILE_SYMBOL_TOP,
    );
    symbol.paint(&painter, symbol_position);

    let name = text::wrapped(
        &painter,
        &content.name,
        style::TILE_NAME_SIZE,
        style::TEXT,
        rect.width() - 2.0 * style::TILE_PADDING,
        Align::Center,
    );
    let name_position = Pos2::new(rect.center().x, rect.top() + style::TILE_NAME_TOP);
    name.paint(&painter, name_position);

    response
}
