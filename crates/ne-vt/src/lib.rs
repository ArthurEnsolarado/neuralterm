//! The terminal engine behind a small trait, so the implementation can be swapped.

mod color;
mod resize;
mod screen;
mod view;

#[cfg(test)]
mod tests;

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use alacritty_terminal::Term;
use alacritty_terminal::event::{Event, EventListener};
use alacritty_terminal::event_loop::{EventLoop, EventLoopSender, Msg};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::{Config, Osc52};
use crossbeam_channel::{Receiver, Sender};

pub use color::{Palette, mix};
pub use ne_pty::{Command, Size, default_shell};
pub use screen::{Cell, Screen, style};
pub use view::{Modes, MouseReporting, Scroll, SelectKind};

/// What the window needs to react to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VtEvent {
    /// The screen changed.
    Redraw,
    /// The program set the window title, or cleared it.
    Title(Option<String>),
    Bell,
    /// The program running in the terminal ended.
    Exit,
}

pub trait VtEngine {
    /// Sends bytes to the running program.
    fn input(&self, bytes: Vec<u8>);
    fn resize(&mut self, size: Size);
    /// Copies the visible screen into `out`, reusing its buffer.
    fn snapshot(&self, out: &mut Screen);
    fn modes(&self) -> Modes;
    fn scroll(&mut self, to: Scroll);
    /// Starts a selection at a (column, row) of the screen.
    fn select_start(&mut self, at: (usize, usize), right_half: bool, kind: SelectKind);
    fn select_update(&mut self, at: (usize, usize), right_half: bool);
    fn select_clear(&mut self);
    fn selection_text(&self) -> Option<String>;
    /// Address of the hyperlink under a cell.
    fn link_at(&self, col: usize, row: usize) -> Option<String>;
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

fn config() -> Config {
    Config {
        scrolling_history: 10_000,
        // Programs may not read or write the clipboard behind the user's back.
        osc52: Osc52::Disabled,
        ..Config::default()
    }
}

/// [`VtEngine`] built on `alacritty_terminal`.
pub struct AlacrittyEngine {
    term: Arc<FairMutex<Term<Proxy>>>,
    sender: EventLoopSender,
    events: Receiver<Event>,
    redraw_pending: Arc<AtomicBool>,
    size: Size,
    palette: Palette,
}

impl AlacrittyEngine {
    /// Starts `command` and the IO thread that reads its output.
    ///
    /// `waker` is called from the IO thread when there is something in [`VtEngine::next_event`].
    pub fn spawn(
        command: &Command,
        size: Size,
        palette: Palette,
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

        let term = Term::new(config(), &Dims(size), proxy.clone());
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
            palette,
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
        if cfg!(windows) {
            resize::keeping_top(&mut self.term.lock(), Dims(size));
        } else {
            self.term.lock().resize(Dims(size));
        }
        self.send(Msg::Resize(size.into()));
    }

    fn snapshot(&self, out: &mut Screen) {
        screen::copy_screen(&self.term.lock(), &self.palette, out);
    }

    fn modes(&self) -> Modes {
        view::modes(&self.term.lock())
    }

    fn scroll(&mut self, to: Scroll) {
        view::scroll(&mut self.term.lock(), to);
    }

    fn select_start(&mut self, at: (usize, usize), right_half: bool, kind: SelectKind) {
        view::select_start(&mut self.term.lock(), at, right_half, kind);
    }

    fn select_update(&mut self, at: (usize, usize), right_half: bool) {
        view::select_update(&mut self.term.lock(), at, right_half);
    }

    fn select_clear(&mut self) {
        self.term.lock().selection = None;
    }

    fn selection_text(&self) -> Option<String> {
        self.term.lock().selection_to_string()
    }

    fn link_at(&self, col: usize, row: usize) -> Option<String> {
        view::link_at(&self.term.lock(), col, row)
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
                Event::ColorRequest(index, format) => {
                    let color = self.palette.lookup(index, self.term.lock().colors());
                    self.input(format(color::unpack(color)).into_bytes());
                }
                Event::Title(title) => return Some(VtEvent::Title(Some(title))),
                Event::ResetTitle => return Some(VtEvent::Title(None)),
                Event::Bell => return Some(VtEvent::Bell),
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
