//! Resizing the way the Windows pseudoconsole does it.
//!
//! After a resize, ConPTY draws its whole screen again, and it never brings lines
//! back from the history: a taller or wider window gets blank lines at the bottom.
//! A terminal that does bring them back has them painted over by that redraw, and
//! they are gone. So here the line at the top of the screen stays at the top.

use alacritty_terminal::Term;
use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::{Dimensions, Grid};
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::TermMode;
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::vte::ansi::Handler;

pub fn keeping_top<T: EventListener>(term: &mut Term<T>, size: impl Dimensions) {
    // The history belongs to the main screen, also while a full-screen program runs.
    // Coming back clears the other one, which ConPTY is about to draw again anyway.
    let full_screen = term.mode().contains(TermMode::ALT_SCREEN);
    if full_screen {
        term.swap_alt();
    }

    let top = Top::of(term.grid());
    term.resize(size);
    let brought_back = top.row_in(term.grid());
    if brought_back > 0 {
        term.scroll_up(brought_back);
        let grid = term.grid_mut();
        grid.cursor.point.line -= brought_back;
        grid.saved_cursor.point.line =
            Line((grid.saved_cursor.point.line.0 - brought_back as i32).max(0));
    }

    if full_screen {
        term.swap_alt();
    }
}

/// Whether the text of a row goes on in the next one.
fn wraps(grid: &Grid<Cell>, line: i32) -> bool {
    grid[Line(line)][Column(grid.columns() - 1)]
        .flags
        .contains(Flags::WRAPLINE)
}

/// The place in the text where the screen began. Unlike a number of rows, it can be
/// found again after a new width has wrapped the text differently.
struct Top {
    /// Lines of text that start below the top row, down to the cursor.
    lines_below: usize,
    /// Characters of the top line of text that were already above the screen.
    above: usize,
}

impl Top {
    fn of(grid: &Grid<Cell>) -> Self {
        let oldest = -(grid.history_size() as i32);
        let rows_above = (oldest..0).rev().take_while(|&line| wraps(grid, line));
        Self {
            lines_below: (1..=grid.cursor.point.line.0)
                .filter(|line| !wraps(grid, line - 1))
                .count(),
            above: rows_above.count() * grid.columns(),
        }
    }

    /// Row where that place is now; 0 if it is at the top or above it.
    fn row_in(&self, grid: &Grid<Cell>) -> usize {
        let oldest = -(grid.history_size() as i32);
        let mut line = grid.cursor.point.line.0;
        let mut lines_below = self.lines_below;
        while line > oldest {
            if !wraps(grid, line - 1) {
                if lines_below == 0 {
                    break;
                }
                lines_below -= 1;
            }
            line -= 1;
        }
        // Rounded up: a row drawn twice is better than a piece of text drawn over.
        let row = line + self.above.div_ceil(grid.columns()) as i32;
        usize::try_from(row).unwrap_or(0)
    }
}
