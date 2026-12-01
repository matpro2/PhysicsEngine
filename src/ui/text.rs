//! Drawing of scientific text.
//!
//! The egui font has neither "⁺" nor "⁻", and silently drops the bar of "ν̄" and
//! "m̄". An antineutrino would then be displayed as a neutrino, so superscripts
//! and bars are drawn here.

use super::style;
use eframe::egui::text::{CCursor, LayoutJob, TextFormat};
use eframe::egui::{Align, Align2, Color32, FontId, Painter, Pos2, Rect, Stroke};

/// Unicode "combining macron" character, placed after the letter it applies to.
const OVERBAR: char = '\u{304}';

/// Draws `text` and returns the occupied rectangle.
pub fn draw(
    painter: &Painter,
    position: Pos2,
    anchor: Align2,
    text: &str,
    size: f32,
    color: Color32,
) -> Rect {
    let mut job = LayoutJob::default();
    // Positions (in characters) of the letters that need a bar.
    let mut barred = Vec::new();
    let mut count = 0;
    let mut previous = ' ';

    for character in text.chars() {
        if character == OVERBAR {
            barred.push((count - 1, previous));
            continue;
        }
        let (drawn, drawn_size) = match plain_character(character) {
            Some(plain) => (plain, size * style::SUPERSCRIPT_RATIO),
            None => (character, size),
        };
        let mut format = TextFormat::simple(FontId::proportional(drawn_size), color);
        if drawn_size < size {
            format.valign = Align::TOP;
        }
        job.append(&drawn.to_string(), 0.0, format);
        count += 1;
        previous = character;
    }

    let galley = painter.layout_job(job);
    let rect = anchor.anchor_size(position, galley.size());

    for (index, letter) in barred {
        let left = galley.pos_from_cursor(CCursor::new(index)).left();
        let right = galley.pos_from_cursor(CCursor::new(index + 1)).left();
        let y = rect.top() + size * overbar_offset_ratio(letter);
        let width = (size * style::OVERBAR_WIDTH_RATIO).max(style::OVERBAR_MIN_WIDTH);
        painter.line_segment(
            [
                Pos2::new(rect.left() + left, y),
                Pos2::new(rect.left() + right, y),
            ],
            Stroke::new(width, color),
        );
    }

    painter.galley(rect.min, galley, color);
    rect
}

fn overbar_offset_ratio(letter: char) -> f32 {
    match letter {
        'b' | 'd' | 't' => style::OVERBAR_OFFSET_TALL_RATIO,
        _ => style::OVERBAR_OFFSET_RATIO,
    }
}

/// Plain equivalent of a superscript. "²" is absent: the font has it.
fn plain_character(character: char) -> Option<char> {
    match character {
        '⁺' => Some('+'),
        '⁻' => Some('−'),
        '¹' => Some('1'),
        '⁸' => Some('8'),
        _ => None,
    }
}
