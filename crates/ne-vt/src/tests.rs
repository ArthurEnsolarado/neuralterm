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

fn resized(term: &mut Term<VoidListener>, cols: u16, rows: u16) {
    let size = Size {
        cols,
        rows,
        cell_width: 8,
        cell_height: 16,
    };
    resize::keeping_top(term, Dims(size));
}

fn oldest_row(term: &mut Term<VoidListener>) -> String {
    view::scroll(term, Scroll::Top);
    let text = screen(term).row_text(0);
    view::scroll(term, Scroll::Bottom);
    text
}

#[test]
fn a_taller_window_keeps_the_history_out_of_the_way() {
    let mut term = term(b"1\r\n2\r\n3\r\n4\r\n5\r\n6");
    resized(&mut term, 20, 6);
    assert_eq!(screen(&term).row_text(0), "3");
    assert_eq!(screen(&term).history, 2);
    assert_eq!(screen(&term).cursor, Some((1, 3)));
    // What ConPTY sends next: its own screen, blank at the bottom.
    feed(
        &mut term,
        b"\x1b[H3\x1b[K\r\n4\x1b[K\r\n5\x1b[K\r\n6\x1b[K\r\n\x1b[K\r\n\x1b[K\x1b[4;2H",
    );
    assert_eq!(oldest_row(&mut term), "1");
}

#[test]
fn shorter_then_taller_loses_nothing() {
    let mut term = term(b"1\r\n2\r\n3\r\n$");
    resized(&mut term, 20, 2);
    resized(&mut term, 20, 4);
    assert_eq!(screen(&term).row_text(0), "3");
    assert_eq!(screen(&term).row_text(1), "$");
    assert_eq!(oldest_row(&mut term), "1");
}

#[test]
fn a_wider_window_never_draws_over_a_line_cut_by_the_top() {
    // 30 characters take two rows of 20, and one row of 40. The screen starts
    // halfway through the first long line.
    let long = "x".repeat(30);
    let mut term = term(format!("old\r\n{long}\r\n{long}\r\n$").as_bytes());
    assert_eq!(screen(&term).history, 2);
    resized(&mut term, 40, 4);
    assert_eq!(screen(&term).history, 2);
    // ConPTY only has the second half of that line, and draws it at the top.
    let redraw = format!(
        "\x1b[H{}\x1b[K\r\n{long}\x1b[K\r\n$\x1b[K\r\n\x1b[K",
        "x".repeat(10)
    );
    feed(&mut term, redraw.as_bytes());
    assert_eq!(oldest_row(&mut term), "old");
    view::scroll(&mut term, Scroll::Top);
    assert_eq!(
        screen(&term).row_text(1),
        long,
        "the whole line is still there"
    );
}

#[test]
fn a_wider_window_keeps_whole_lines_where_they_were() {
    // Here the screen starts at the beginning of a line.
    let long = "x".repeat(30);
    let mut term = term(format!("old\r\n{long}\r\n$").as_bytes());
    assert_eq!(screen(&term).history, 0);
    resized(&mut term, 15, 4);
    resized(&mut term, 40, 4);
    assert_eq!(oldest_row(&mut term), "old");
}
#[test]
fn resizing_during_a_full_screen_program_keeps_the_history() {
    let mut term = term(b"1\r\n2\r\n3\r\n4\r\n5\r\n6\x1b[?1049h\x1b[Heditor");
    resized(&mut term, 20, 8);
    assert!(view::modes(&term).alt_screen);
    feed(&mut term, b"\x1b[?1049l");
    assert_eq!(screen(&term).row_text(0), "3");
    assert_eq!(oldest_row(&mut term), "1");
}
