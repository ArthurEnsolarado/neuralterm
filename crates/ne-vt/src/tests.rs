use alacritty_terminal::Term;
use alacritty_terminal::event::VoidListener;
use alacritty_terminal::vte::ansi::Processor;

use super::*;
use crate::screen::copy_screen;

const PALETTE: Palette = Palette::NEURAL_DARK;

fn term(bytes: &[u8]) -> Term<VoidListener> {
    let size = Size {
        cols: 20,
        rows: 4,
        cell_width: 8,
        cell_height: 16,
    };
    let mut term = Term::new(config(), &Dims(size), VoidListener);
    feed(&mut term, bytes);
    term
}

fn feed(term: &mut Term<VoidListener>, bytes: &[u8]) {
    let mut parser: Processor = Processor::new();
    parser.advance(term, bytes);
}

fn screen(term: &Term<VoidListener>) -> Screen {
    let mut out = Screen::default();
    copy_screen(term, &PALETTE, &mut out);
    out
}

#[test]
fn copies_text_and_cursor() {
    let screen = screen(&term(b"hello\r\n$> "));
    assert_eq!(screen.row_text(0), "hello");
    assert_eq!(screen.row_text(1), "$>");
    assert_eq!(screen.cursor, Some((3, 1)));
}

#[test]
fn hidden_cursor_is_not_reported() {
    assert_eq!(screen(&term(b"\x1b[?25l")).cursor, None);
}

#[test]
fn ansi_256_and_truecolor() {
    let screen = screen(&term(b"\x1b[31mA\x1b[38;5;196mB\x1b[38;2;1;2;3mC\x1b[0mD"));
    let colors: Vec<u32> = screen.cells[..4].iter().map(|cell| cell.fg).collect();
    assert_eq!(
        colors,
        [
            PALETTE.ansi[1],
            0x00ff_0000,
            0x0001_0203,
            PALETTE.foreground
        ]
    );
}

#[test]
fn attributes_and_inverse() {
    let screen = screen(&term(b"\x1b[1;3;4;9mA\x1b[0m\x1b[7mB"));
    let a = screen.cells[0];
    assert_eq!(
        a.style,
        style::BOLD | style::ITALIC | style::UNDERLINE | style::STRIKEOUT
    );
    assert_eq!(a.fg, PALETTE.bold_foreground);
    let b = screen.cells[1];
    assert_eq!((b.fg, b.bg), (PALETTE.background, PALETTE.foreground));
}

#[test]
fn wide_characters_take_two_cells() {
    let screen = screen(&term("漢x".as_bytes()));
    assert_eq!(screen.cells[0].style, style::WIDE);
    assert_eq!(screen.cells[1].c, ' ');
    assert_eq!(screen.cells[2].c, 'x');
}

#[test]
fn history_scrolls_back_and_returns() {
    let mut term = term(b"first\r\n2\r\n3\r\n4\r\n5\r\n6");
    assert_eq!(screen(&term).row_text(0), "3");
    assert_eq!(screen(&term).history, 2);
    view::scroll(&mut term, Scroll::Top);
    assert_eq!(screen(&term).row_text(0), "first");
    assert_eq!(screen(&term).cursor, None);
    view::scroll(&mut term, Scroll::Bottom);
    assert_eq!(screen(&term).scrolled, 0);
}

#[test]
fn selects_characters_words_and_lines() {
    let mut term = term(b"one two three");
    view::select_start(&mut term, (4, 0), false, SelectKind::Characters);
    view::select_update(&mut term, (6, 0), true);
    assert_eq!(term.selection_to_string().as_deref(), Some("two"));
    assert_eq!(screen(&term).cells[4].bg, PALETTE.selection);
    assert_eq!(screen(&term).cells[3].bg, PALETTE.background);

    view::select_start(&mut term, (9, 0), false, SelectKind::Word);
    assert_eq!(term.selection_to_string().as_deref(), Some("three"));

    view::select_start(&mut term, (1, 0), false, SelectKind::Line);
    assert_eq!(
        term.selection_to_string().as_deref(),
        Some("one two three\n")
    );
}

#[test]
fn reports_modes_asked_by_programs() {
    let term = term(b"\x1b[?2004h\x1b[?1002h\x1b[?1006h\x1b[?1049h\x1b[?1h");
    let modes = view::modes(&term);
    assert!(modes.bracketed_paste && modes.sgr_mouse && modes.alt_screen && modes.app_cursor);
    assert_eq!(modes.mouse, MouseReporting::Drag);
}

#[test]
fn hyperlinks_are_underlined_and_readable() {
    let term = term(b"\x1b]8;;https://example.com\x1b\\site\x1b]8;;\x1b\\ plain");
    assert_eq!(
        view::link_at(&term, 1, 0).as_deref(),
        Some("https://example.com")
    );
    assert_eq!(view::link_at(&term, 6, 0), None);
    assert_eq!(screen(&term).cells[0].style, style::UNDERLINE);
}
