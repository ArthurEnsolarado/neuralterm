//! The terminal engine behind a small trait, so the implementation can be swapped.

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use alacritty_terminal::Term;
use alacritty_terminal::event::{Event, EventListener};
use alacritty_terminal::event_loop::{EventLoop, EventLoopSender, Msg};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::Config;
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::vte::ansi::CursorShape;
use crossbeam_channel::{Receiver, Sender};

pub use ne_pty::{Command, Size, default_shell};

/// The visible part of the terminal, as plain characters.
#[derive(Debug, Default)]
pub struct Screen {
    pub cols: usize,
    pub rows: usize,
    /// `cols * rows` characters, row by row.
    pub cells: Vec<char>,
    /// Column and row of the cursor, when it is visible.
    pub cursor: Option<(usize, usize)>,
}

impl Screen {
    /// Text of one row, without trailing spaces.
    pub fn row_text(&self, row: usize) -> String {
        let start = row * self.cols;
        let text: String = self.cells[start..start + self.cols].iter().collect();
        text.trim_end().to_owned()
    }
}

/// What the window needs to react to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VtEvent {
    /// The screen changed.
    Redraw,
    /// The program running in the terminal ended.
    Exit,
}

pub trait VtEngine {
    /// Sends bytes to the running program.
    fn input(&self, bytes: Vec<u8>);
    fn resize(&mut self, size: Size);
    /// Copies the visible screen into `out`, reusing its buffer.
    fn snapshot(&self, out: &mut Screen);
    /// True when arrow keys must be sent in application mode.
    fn app_cursor(&self) -> bool;
    /// Next pending event, if any.
    fn next_event(&mut self) -> Option<VtEvent>;
}

/// Hands events from the IO thread to the UI thread.
#[derive(Clone)]
struct Proxy {
    events: Sender<Event>,
    redraw_pending: Arc<AtomicBool>,
    waker: Arc<dyn Fn() + Send + Sync>,
}

impl EventListener for Proxy {
    fn send_event(&self, event: Event) {
        // A flood of output must not queue a flood of redraws.
        if matches!(event, Event::Wakeup) && self.redraw_pending.swap(true, Ordering::AcqRel) {
            return;
        }
        if self.events.send(event).is_ok() {
            (self.waker)();
        }
    }
}

struct Dims(Size);

impl Dimensions for Dims {
    fn total_lines(&self) -> usize {
        self.screen_lines()
    }

    fn screen_lines(&self) -> usize {
        usize::from(self.0.rows)
    }

    fn columns(&self) -> usize {
        usize::from(self.0.cols)
    }
}

/// [`VtEngine`] built on `alacritty_terminal`.
pub struct AlacrittyEngine {
    term: Arc<FairMutex<Term<Proxy>>>,
    sender: EventLoopSender,
    events: Receiver<Event>,
    redraw_pending: Arc<AtomicBool>,
    size: Size,
}

impl AlacrittyEngine {
    /// Starts `command` and the IO thread that reads its output.
    ///
    /// `waker` is called from the IO thread when there is something in [`VtEngine::next_event`].
    pub fn spawn(
        command: &Command,
        size: Size,
        waker: impl Fn() + Send + Sync + 'static,
    ) -> io::Result<Self> {
        let pty = ne_pty::spawn(command, size)?;
        let (sender, events) = crossbeam_channel::unbounded();
        let redraw_pending = Arc::new(AtomicBool::new(false));
        let proxy = Proxy {
            events: sender,
            redraw_pending: redraw_pending.clone(),
            waker: Arc::new(waker),
        };

        let term = Term::new(Config::default(), &Dims(size), proxy.clone());
        let term = Arc::new(FairMutex::new(term));
        let io_loop = EventLoop::new(term.clone(), proxy, pty, false, false)?;
        let sender = io_loop.channel();
        io_loop.spawn();

        Ok(Self {
            term,
            sender,
            events,
            redraw_pending,
            size,
        })
    }

    fn send(&self, message: Msg) {
        // This only fails when the IO thread is gone, and then there is nobody to tell.
        let _ = self.sender.send(message);
    }
}

impl VtEngine for AlacrittyEngine {
    fn input(&self, bytes: Vec<u8>) {
        self.send(Msg::Input(bytes.into()));
    }

    fn resize(&mut self, size: Size) {
        self.size = size;
        self.term.lock().resize(Dims(size));
        self.send(Msg::Resize(size.into()));
    }

    fn snapshot(&self, out: &mut Screen) {
        copy_screen(&self.term.lock(), out);
    }

    fn app_cursor(&self) -> bool {
        use alacritty_terminal::term::TermMode;
        self.term.lock().mode().contains(TermMode::APP_CURSOR)
    }

    fn next_event(&mut self) -> Option<VtEvent> {
        while let Ok(event) = self.events.try_recv() {
            match event {
                Event::Wakeup => {
                    self.redraw_pending.store(false, Ordering::Release);
                    return Some(VtEvent::Redraw);
                }
                // ConPTY asks for the cursor position at startup and waits for the answer.
                Event::PtyWrite(text) => self.input(text.into_bytes()),
                Event::TextAreaSizeRequest(format) => {
                    self.input(format(self.size.into()).into_bytes());
                }
                Event::Exit | Event::ChildExit(_) => return Some(VtEvent::Exit),
                _ => {}
            }
        }
        None
    }
}

impl Drop for AlacrittyEngine {
    fn drop(&mut self) {
        self.send(Msg::Shutdown);
    }
}

fn copy_screen<T: EventListener>(term: &Term<T>, out: &mut Screen) {
    out.cols = term.columns();
    out.rows = term.screen_lines();
    out.cells.clear();
    out.cells.resize(out.cols * out.rows, ' ');

    let content = term.renderable_content();
    let offset = content.display_offset as i32;
    let blank = Flags::HIDDEN | Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER;

    for indexed in content.display_iter {
        let Ok(row) = usize::try_from(indexed.point.line.0 + offset) else {
            continue;
        };
        let col = indexed.point.column.0;
        let c = indexed.cell.c;
        if row < out.rows && !indexed.cell.flags.intersects(blank) && !c.is_control() {
            out.cells[row * out.cols + col] = c;
        }
    }

    let cursor = content.cursor;
    out.cursor = usize::try_from(cursor.point.line.0 + offset)
        .ok()
        .filter(|row| *row < out.rows && cursor.shape != CursorShape::Hidden)
        .map(|row| (cursor.point.column.0, row));
}

#[cfg(test)]
mod tests {
    use super::*;
    use alacritty_terminal::event::VoidListener;
    use alacritty_terminal::vte::ansi::Processor;

    fn screen_after(bytes: &[u8]) -> Screen {
        let size = Size {
            cols: 20,
            rows: 4,
            cell_width: 8,
            cell_height: 16,
        };
        let mut term = Term::new(Config::default(), &Dims(size), VoidListener);
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, bytes);
        let mut screen = Screen::default();
        copy_screen(&term, &mut screen);
        screen
    }

    #[test]
    fn copies_text_and_cursor() {
        let screen = screen_after(b"hello\r\n$> ");
        assert_eq!(screen.row_text(0), "hello");
        assert_eq!(screen.row_text(1), "$>");
        assert_eq!(screen.cursor, Some((3, 1)));
    }

    #[test]
    fn escape_sequences_do_not_show_as_text() {
        let screen = screen_after(b"\x1b[31mred\x1b[0m");
        assert_eq!(screen.row_text(0), "red");
    }

    #[test]
    fn hidden_cursor_is_not_reported() {
        assert_eq!(screen_after(b"\x1b[?25l").cursor, None);
    }
}
