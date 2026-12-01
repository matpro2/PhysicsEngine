//! Drawing of scientific text.
//!
//! The egui font has neither "⁺" nor "⁻", and silently drops the bar of "ν̄" and
//! "m̄". An antineutrino would then be displayed as a neutrino, so superscripts
//! and bars are drawn here.

use super::style;
use eframe::egui::text::{CCursor, LayoutJob, TextFormat};
use eframe::egui::{Align, Color32, FontId, Galley, Painter, Pos2, Stroke, Vec2};
use std::sync::Arc;

/// Unicode "combining macron" character, placed after the letter it applies to.
const OVERBAR: char = '\u{304}';

/// Text that is laid out and ready to be painted.
pub struct TextBlock {
    galley: Arc<Galley>,
    bars: Vec<Bar>,
    color: Color32,
}

/// A bar over one letter.
struct Bar {
    /// Position of the letter, in characters.
    index: usize,
    letter: char,
    size: f32,
}

/// One line of text.
pub fn line(painter: &Painter, text: &str, size: f32, color: Color32) -> TextBlock {
    let mut builder = Builder::new(color);
    builder.append(text, size);
    builder.layout(painter)
}

/// A symbol followed by its subscript, if any.
pub fn symbol(
    painter: &Painter,
    symbol: &str,
    subscript: Option<&str>,
    size: f32,
    color: Color32,
) -> TextBlock {
    let mut builder = Builder::new(color);
    builder.append(symbol, size);
    if let Some(subscript) = subscript {
        builder.append(subscript, size * style::SUBSCRIPT_RATIO);
    }
    builder.layout(painter)
}

/// Text on several lines. With `Align::Center`, it is painted around the
/// position instead of to its right.
pub fn wrapped(
    painter: &Painter,
    text: &str,
    size: f32,
    color: Color32,
    max_width: f32,
    align: Align,
) -> TextBlock {
    let mut builder = Builder::new(color);
    builder.job.wrap.max_width = max_width;
    builder.job.halign = align;
    builder.append(text, size);
    builder.layout(painter)
}

impl TextBlock {
    pub fn size(&self) -> Vec2 {
        self.galley.size()
    }

    pub fn paint(&self, painter: &Painter, position: Pos2) {
        for bar in &self.bars {
            let start = self.galley.pos_from_cursor(CCursor::new(bar.index));
            let end = self.galley.pos_from_cursor(CCursor::new(bar.index + 1));
            let y = position.y + start.top() + bar.size * overbar_offset_ratio(bar.letter);
            let width = (bar.size * style::OVERBAR_WIDTH_RATIO).max(style::OVERBAR_MIN_WIDTH);
            painter.line_segment(
                [
                    Pos2::new(position.x + start.left(), y),
                    Pos2::new(position.x + end.left(), y),
                ],
                Stroke::new(width, self.color),
            );
        }
        painter.galley(position, self.galley.clone(), self.color);
    }
}

/// Gathers the characters and the bars before the layout.
struct Builder {
    job: LayoutJob,
    bars: Vec<Bar>,
    color: Color32,
    count: usize,
}

impl Builder {
    fn new(color: Color32) -> Self {
        Self {
            job: LayoutJob::default(),
            bars: Vec::new(),
            color,
            count: 0,
        }
    }

    fn append(&mut self, text: &str, size: f32) {
        let mut previous = ' ';
        for character in text.chars() {
            if character == OVERBAR {
                // A bar with no letter before it has nothing to cover.
                if let Some(index) = self.count.checked_sub(1) {
                    self.bars.push(Bar {
                        index,
                        letter: previous,
                        size,
                    });
                }
                continue;
            }
            // Superscripts sit at the top of the line, everything else at the bottom.
            let (drawn, drawn_size, valign) = match plain_character(character) {
                Some(plain) => (plain, size * style::SUPERSCRIPT_RATIO, Align::TOP),
                None => (character, size, Align::BOTTOM),
            };
            let mut format = TextFormat::simple(FontId::proportional(drawn_size), self.color);
            format.valign = valign;
            self.job.append(&drawn.to_string(), 0.0, format);
            self.count += 1;
            previous = character;
        }
    }

    fn layout(self, painter: &Painter) -> TextBlock {
        TextBlock {
            galley: painter.layout_job(self.job),
            bars: self.bars,
            color: self.color,
        }
    }
}

fn overbar_offset_ratio(letter: char) -> f32 {
    match letter {
        'b' | 'd' | 't' | '3' => style::OVERBAR_OFFSET_TALL_RATIO,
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
