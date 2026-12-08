//! Scrolling, selection, links and modes: what the user does with the screen.

use alacritty_terminal::Term;
use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::{Dimensions, Scroll as GridScroll};
use alacritty_terminal::index::{Column, Line, Point, Side};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::term::TermMode;

/// How to move through the history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scroll {
    /// Positive goes back in time.
    Lines(i32),
    PageUp,
    PageDown,
    Top,
    Bottom,
}

/// What a selection grows by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectKind {
    Characters,
    Word,
    Line,
}

/// Which mouse events the running program asked for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MouseReporting {
    #[default]
    Off,
    Clicks,
    /// Clicks, and movement while a button is held.
    Drag,
    /// Clicks and all movement.
    Motion,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modes {
    pub app_cursor: bool,
    pub bracketed_paste: bool,
    pub alt_screen: bool,
    /// The wheel sends arrow keys while on the alternate screen.
    pub alternate_scroll: bool,
    pub focus_events: bool,
    pub sgr_mouse: bool,
    pub mouse: MouseReporting,
}

pub(crate) fn modes<T: EventListener>(term: &Term<T>) -> Modes {
    let mode = term.mode();
    let mouse = if mode.contains(TermMode::MOUSE_MOTION) {
        MouseReporting::Motion
    } else if mode.contains(TermMode::MOUSE_DRAG) {
        MouseReporting::Drag
    } else if mode.contains(TermMode::MOUSE_REPORT_CLICK) {
        MouseReporting::Clicks
    } else {
        MouseReporting::Off
    };
    Modes {
        app_cursor: mode.contains(TermMode::APP_CURSOR),
        bracketed_paste: mode.contains(TermMode::BRACKETED_PASTE),
        alt_screen: mode.contains(TermMode::ALT_SCREEN),
        alternate_scroll: mode.contains(TermMode::ALTERNATE_SCROLL),
        focus_events: mode.contains(TermMode::FOCUS_IN_OUT),
        sgr_mouse: mode.contains(TermMode::SGR_MOUSE),
        mouse,
    }
}

/// Grid position of a cell on screen, which moves when the view is scrolled.
fn point<T: EventListener>(term: &Term<T>, col: usize, row: usize) -> Point {
    let row = row.min(term.screen_lines() - 1) as i32;
    let offset = term.grid().display_offset() as i32;
    Point::new(Line(row - offset), Column(col.min(term.columns() - 1)))
}

fn side(right_half: bool) -> Side {
    if right_half { Side::Right } else { Side::Left }
}

pub(crate) fn scroll<T: EventListener>(term: &mut Term<T>, to: Scroll) {
    term.scroll_display(match to {
        Scroll::Lines(lines) => GridScroll::Delta(lines),
        Scroll::PageUp => GridScroll::PageUp,
        Scroll::PageDown => GridScroll::PageDown,
        Scroll::Top => GridScroll::Top,
        Scroll::Bottom => GridScroll::Bottom,
    });
}

pub(crate) fn select_start<T: EventListener>(
    term: &mut Term<T>,
    (col, row): (usize, usize),
    right_half: bool,
    kind: SelectKind,
) {
    let kind = match kind {
        SelectKind::Characters => SelectionType::Simple,
        SelectKind::Word => SelectionType::Semantic,
        SelectKind::Line => SelectionType::Lines,
    };
    let start = point(term, col, row);
    term.selection = Some(Selection::new(kind, start, side(right_half)));
}

pub(crate) fn select_update<T: EventListener>(
    term: &mut Term<T>,
    (col, row): (usize, usize),
    right_half: bool,
) {
    let end = point(term, col, row);
    if let Some(selection) = &mut term.selection {
        selection.update(end, side(right_half));
    }
}

/// Address of the OSC 8 hyperlink under a cell.
pub(crate) fn link_at<T: EventListener>(term: &Term<T>, col: usize, row: usize) -> Option<String> {
    let at = point(term, col, row);
    term.grid()[at]
        .hyperlink()
        .map(|link| link.uri().to_owned())
}
