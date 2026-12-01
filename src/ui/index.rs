//! Grid of tiles. Knows nothing about particles.

use super::style;
use super::tile::{self, TileContent};
use eframe::egui::{Ui, Vec2};

/// Draws the tiles and returns the position of the clicked one, if any.
pub fn show(ui: &mut Ui, tiles: &[TileContent], selected: Option<usize>) -> Option<usize> {
    ui.spacing_mut().item_spacing = Vec2::splat(style::TILE_GAP);
    // Keep the scroll bar off the last column.
    let columns = column_count(ui.available_width() - style::SCROLL_BAR_SPACE);

    let mut clicked = None;
    for (row_index, row) in tiles.chunks(columns).enumerate() {
        ui.horizontal(|ui| {
            for (column, content) in row.iter().enumerate() {
                let position = row_index * columns + column;
                if tile::show(ui, content, selected == Some(position)).clicked() {
                    clicked = Some(position);
                }
            }
        });
    }
    clicked
}

/// Number of tiles that fit in a row: at least one, even if it is cut off.
fn column_count(available: f32) -> usize {
    let per_tile = style::TILE_SIZE + style::TILE_GAP;
    (((available + style::TILE_GAP) / per_tile) as usize).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn column_count_follows_the_width() {
        let two_tiles = 2.0 * style::TILE_SIZE + style::TILE_GAP;
        assert_eq!(column_count(two_tiles), 2);
        assert_eq!(column_count(two_tiles - 1.0), 1);
        assert_eq!(
            column_count(10.0 * (style::TILE_SIZE + style::TILE_GAP)),
            10
        );
    }

    #[test]
    fn there_is_always_at_least_one_column() {
        assert_eq!(column_count(0.0), 1);
        assert_eq!(column_count(-50.0), 1);
    }
}
