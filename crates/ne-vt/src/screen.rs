//! A plain copy of what is visible, ready to be drawn.

use alacritty_terminal::Term;
use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::vte::ansi::{Color, CursorShape, NamedColor};

use crate::color::{Palette, dim};

/// Bits of [`Cell::style`].
pub mod style {
    pub const BOLD: u8 = 1;
    pub const ITALIC: u8 = 2;
    pub const UNDERLINE: u8 = 4;
    pub const STRIKEOUT: u8 = 8;
    /// The character takes two columns.
    pub const WIDE: u8 = 16;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub c: char,
    pub fg: u32,
    pub bg: u32,
    pub style: u8,
}

/// The visible part of the terminal.
#[derive(Debug, Default)]
pub struct Screen {
    pub cols: usize,
    pub rows: usize,
    /// `cols * rows` cells, row by row.
    pub cells: Vec<Cell>,
    /// Column and row of the cursor, when it is visible.
    pub cursor: Option<(usize, usize)>,
    /// Lines scrolled back from the bottom.
    pub scrolled: usize,
    /// Lines of history available.
    pub history: usize,
}

impl Screen {
    /// Text of one row, without trailing spaces.
    pub fn row_text(&self, row: usize) -> String {
        let start = row * self.cols;
        let text: String = self.cells[start..start + self.cols]
            .iter()
            .map(|cell| cell.c)
            .collect();
        text.trim_end().to_owned()
    }
}

pub(crate) fn copy_screen<T: EventListener>(term: &Term<T>, palette: &Palette, out: &mut Screen) {
    let content = term.renderable_content();
    let overrides = content.colors;
    let background = palette.lookup(NamedColor::Background as usize, overrides);
    let blank = Cell {
        c: ' ',
        fg: palette.lookup(NamedColor::Foreground as usize, overrides),
        bg: background,
        style: 0,
    };

    out.cols = term.columns();
    out.rows = term.screen_lines();
    out.cells.clear();
    out.cells.resize(out.cols * out.rows, blank);

    let offset = content.display_offset as i32;
    out.scrolled = content.display_offset;
    out.history = term.grid().history_size();

    for indexed in content.display_iter {
        let Ok(row) = usize::try_from(indexed.point.line.0 + offset) else {
            continue;
        };
        if row >= out.rows {
            continue;
        }
        let cell = indexed.cell;
        let flags = cell.flags;

        // Bold text in the default color uses the stronger foreground.
        let bold = flags.contains(Flags::BOLD);
        let fg_color = match cell.fg {
            Color::Named(NamedColor::Foreground) if bold => {
                Color::Named(NamedColor::BrightForeground)
            }
            other => other,
        };
        let mut fg = palette.resolve(fg_color, overrides);
        let mut bg = palette.resolve(cell.bg, overrides);
        if flags.contains(Flags::DIM) {
            fg = dim(fg, bg);
        }
        if flags.contains(Flags::INVERSE) {
            std::mem::swap(&mut fg, &mut bg);
        }
        if content
            .selection
            .is_some_and(|selection| selection.contains(indexed.point))
        {
            bg = palette.selection;
        }

        let spacer = Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER;
        let hidden = flags.intersects(Flags::HIDDEN | spacer) || cell.c.is_control();

        let mut look = 0;
        for (flag, bit) in [
            (Flags::BOLD, style::BOLD),
            (Flags::ITALIC, style::ITALIC),
            (Flags::STRIKEOUT, style::STRIKEOUT),
            (Flags::WIDE_CHAR, style::WIDE),
        ] {
            if flags.contains(flag) {
                look |= bit;
            }
        }
        if flags.intersects(Flags::ALL_UNDERLINES) || cell.hyperlink().is_some() {
            look |= style::UNDERLINE;
        }

        out.cells[row * out.cols + indexed.point.column.0] = Cell {
            c: if hidden { ' ' } else { cell.c },
            fg,
            bg,
            style: look,
        };
    }

    let cursor = content.cursor;
    out.cursor = usize::try_from(cursor.point.line.0 + offset)
        .ok()
        .filter(|row| *row < out.rows && cursor.shape != CursorShape::Hidden)
        .map(|row| (cursor.point.column.0, row));
}
