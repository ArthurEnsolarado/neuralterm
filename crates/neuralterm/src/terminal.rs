//! One window and the shell running in it.

use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ne_donut::Donut;
use ne_render::{Button, Chrome, Frame, Layer, Overlay, Painter, Rect};
use ne_vt::{AlacrittyEngine, Command, Palette, Screen, Scroll, Size, VtEngine, VtEvent};
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::keyboard::ModifiersState;
use winit::window::Window;

use crate::mouse::Clicks;
use crate::platform;

const TITLE: &str = "neuralterm";
const INITIAL_GRID: (u16, u16) = (110, 30);
const BORDER: u32 = 0x0023_2c45;
/// The border flashes with this when a program rings the bell.
const BELL_BORDER: u32 = 0x005b_9dff;
/// 92% opaque.
const OPACITY: u8 = 235;
/// Usually only what changed is sent to the screen. Windows may lose what was
/// there without saying so, so the whole window goes again this often.
const WHOLE_TIME: Duration = Duration::from_secs(1);
const BELL_TIME: Duration = Duration::from_millis(120);
const SCROLL_MARKER_TIME: Duration = Duration::from_millis(900);
/// Output floods are drawn at most this often.
const FRAME_TIME: Duration = Duration::from_millis(8);
/// The shell learns of a new size once the window stops changing. Telling it at every
/// step of a drag makes it redraw dozens of times, which fills the history with copies.
const RESIZE_TIME: Duration = Duration::from_millis(120);
/// How often a selection dragged past the edge scrolls.
const AUTOSCROLL_TIME: Duration = Duration::from_millis(50);
/// The donut turns at 20 frames per second.
const DONUT_TIME: Duration = Duration::from_millis(50);
const DONUT_SIZE: (usize, usize) = (22, 11);

type Surface = softbuffer::Surface<Arc<Window>, Arc<Window>>;

pub struct Terminal {
    pub window: Arc<Window>,
    surface: Surface,
    pub painter: Painter,
    pub engine: AlacrittyEngine,
    pub screen: Screen,
    size: Size,
    damage: Vec<Rect>,

    pub focused: bool,
    pub hovered: Option<Button>,
    bell_until: Option<Instant>,
    scroll_marker_until: Option<Instant>,
    /// There is something new to draw.
    dirty: bool,
    /// The copy of the screen is out of date. Not set for a mere turn of the donut,
    /// which then costs no reading of the terminal.
    screen_changed: bool,
    /// A program has taken the whole screen: the donut gets out of its way.
    full_screen: bool,
    /// When to give the text the size of the window.
    resize_at: Option<Instant>,
    drawn_at: Instant,
    /// When the whole window was last sent to the screen. `None`: send it now.
    whole_at: Option<Instant>,

    pub modifiers: ModifiersState,
    pub pointer: PhysicalPosition<f64>,
    pub clicks: Clicks,
    pub strip_clicks: Clicks,
    /// A selection is being dragged.
    pub selecting: bool,
    /// Button held down that the program was told about.
    pub reported_button: Option<u8>,
    pub reported_cell: Option<(usize, usize)>,
    /// Wheel movement that did not add up to a line yet.
    pub wheel: f64,
    pub clipboard: Option<arboard::Clipboard>,
    /// Lines per step of a dragged selection, and when the next step is due.
    autoscroll: Option<(i32, Instant)>,
    /// None when turned off, so it costs nothing.
    donut: Option<Donut>,
    donut_options: DonutOptions,
    donut_started: Instant,
    donut_next: Instant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DonutOptions {
    pub enabled: bool,
    /// Keeps turning when the window is not focused.
    pub always: bool,
}

impl Terminal {
    pub fn open(
        event_loop: &ActiveEventLoop,
        command: &Command,
        donut_options: DonutOptions,
        proxy: EventLoopProxy<()>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let attributes = Window::default_attributes()
            .with_title(TITLE)
            .with_decorations(false)
            .with_visible(false)
            .with_window_icon(platform::icon(32));
        let window = Arc::new(event_loop.create_window(platform::decorate(attributes, BORDER))?);

        platform::set_taskbar_icon(&window, 256);
        let painter = Painter::new(window.scale_factor(), Chrome::NEURAL_DARK)?;
        let (width, height) = painter.window_size(INITIAL_GRID.0, INITIAL_GRID.1);
        let _ = window.request_inner_size(PhysicalSize::new(width, height));
        platform::set_opacity(&window, OPACITY);

        let context = softbuffer::Context::new(window.clone())?;
        let surface = softbuffer::Surface::new(&context, window.clone())?;
        let size = grid_for(&painter, window.inner_size());
        // Lets programs like nfetch report what the terminal is using.
        let mut command = command.clone();
        command.env.extend([
            ("NEURALTERM_PID".to_owned(), std::process::id().to_string()),
            (
                "NEURALTERM_FONT".to_owned(),
                painter.font_family().to_owned(),
            ),
        ]);
        let engine = AlacrittyEngine::spawn(&command, size, Palette::NEURAL_DARK, move || {
            let _ = proxy.send_event(());
        })?;

        let mut terminal = Self {
            window,
            surface,
            painter,
            engine,
            screen: Screen::default(),
            size,
            damage: Vec::new(),
            focused: true,
            hovered: None,
            bell_until: None,
            scroll_marker_until: None,
            dirty: false,
            screen_changed: true,
            full_screen: false,
            resize_at: None,
            drawn_at: Instant::now(),
            whole_at: None,
            modifiers: ModifiersState::empty(),
            pointer: PhysicalPosition::new(0.0, 0.0),
            clicks: Clicks::default(),
            strip_clicks: Clicks::default(),
            selecting: false,
            reported_button: None,
            reported_cell: None,
            wheel: 0.0,
            clipboard: None,
            autoscroll: None,
            donut: None,
            donut_options,
            donut_started: Instant::now(),
            donut_next: Instant::now(),
        };
        if donut_options.enabled {
            terminal.toggle_donut();
        }
        // Draw before showing the window, to avoid a white flash.
        terminal.draw();
        terminal.window.set_visible(true);
        // Showing the window drops its transparency, and what was drawn before
        // may not have been kept.
        platform::set_opacity(&terminal.window, OPACITY);
        terminal.show_whole();
        Ok(terminal)
    }

    /// Handles what the IO thread reported. Returns `false` when the program ended.
    pub fn process_events(&mut self) -> bool {
        while let Some(event) = self.engine.next_event() {
            match event {
                VtEvent::Redraw => self.redraw_soon(),
                VtEvent::Title(title) => {
                    self.window.set_title(window_title(title.as_deref()));
                }
                VtEvent::Bell => {
                    self.bell_until = Some(Instant::now() + BELL_TIME);
                    platform::set_border(&self.window, BELL_BORDER);
                    self.redraw_soon();
                }
                VtEvent::Exit => return false,
            }
        }
        true
    }

    pub fn redraw_soon(&mut self) {
        self.screen_changed = true;
        self.dirty = true;
    }

    /// Asks for the whole window to be sent to the screen again.
    pub fn show_whole(&mut self) {
        self.whole_at = None;
        self.window.request_redraw();
    }

    /// Called before the event loop sleeps. Returns when it must wake up again.
    pub fn tick(&mut self, now: Instant) -> Option<Instant> {
        if self.bell_until.is_some_and(|until| now >= until) {
            self.bell_until = None;
            platform::set_border(&self.window, BORDER);
            self.dirty = true;
        }
        if self.scroll_marker_until.is_some_and(|until| now >= until) {
            self.scroll_marker_until = None;
            self.dirty = true;
        }

        if let Some((lines, due)) = self.autoscroll
            && now >= due
        {
            self.autoscroll = Some((lines, now + AUTOSCROLL_TIME));
            self.autoscroll_step(lines);
        }
        if self.resize_at.is_some_and(|at| now >= at) {
            self.resize_at = None;
            self.resize_grid();
        }
        let turning = self.donut_is_turning();
        if turning && now >= self.donut_next {
            // Timed, not counted: after a stall the donut jumps instead of running slow.
            let seconds = self.donut_started.elapsed().as_secs_f32();
            if let Some(donut) = &mut self.donut {
                donut.render(seconds);
            }
            self.donut_next = now + DONUT_TIME;
            self.dirty = true;
        }

        let mut wake = [
            self.bell_until,
            self.scroll_marker_until,
            self.autoscroll.map(|(_, due)| due),
            turning.then_some(self.donut_next),
            self.resize_at,
        ]
        .into_iter()
        .flatten()
        .min();
        if self.dirty {
            let next_frame = self.drawn_at + FRAME_TIME;
            if now >= next_frame {
                self.dirty = false;
                self.window.request_redraw();
            } else {
                wake = Some(wake.map_or(next_frame, |wake| wake.min(next_frame)));
            }
        }
        wake
    }

    pub fn draw(&mut self) {
        let size = self.window.inner_size();
        let (Some(width), Some(height)) =
            (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        else {
            return;
        };
        // Asked first: presenting, below, marks the whole window as painted.
        let asked = platform::repaint_pending(&self.window);
        // A failure here is passing (a display change, say): the next event draws again.
        if self.surface.resize(width, height).is_err() {
            return;
        }
        let Ok(mut buffer) = self.surface.buffer_mut() else {
            return;
        };

        if std::mem::take(&mut self.screen_changed) {
            self.engine.snapshot(&mut self.screen);
            self.full_screen = self.engine.modes().alt_screen;
        }
        let overlay = Overlay {
            focused: self.focused,
            hovered: self.hovered,
            maximized: self.window.is_maximized(),
            scroll_marker: self.scroll_marker_until.is_some(),
            border: (!platform::SYSTEM_BORDER).then_some(if self.bell_until.is_some() {
                BELL_BORDER
            } else {
                BORDER
            }),
        };
        let keep = buffer.age() == 1;
        self.painter.paint(
            &mut buffer,
            (size.width, size.height),
            Frame {
                screen: &self.screen,
                layer: self
                    .donut
                    .as_ref()
                    .filter(|_| !self.full_screen)
                    .map(|donut| Layer {
                        cols: donut.cols(),
                        rows: donut.rows(),
                        cells: donut.cells(),
                    }),
                overlay,
            },
            keep,
            &mut self.damage,
        );
        self.drawn_at = Instant::now();

        join_rows(&mut self.damage);
        let damage: Vec<softbuffer::Rect> = self.damage.iter().filter_map(damage_rect).collect();
        // The buffer always holds the whole picture, so all of it can be sent
        // at any time. Nothing changed means the system asked for a redraw.
        let whole =
            asked || damage.is_empty() || self.whole_at.is_none_or(|at| at.elapsed() >= WHOLE_TIME);
        let _ = if whole {
            self.whole_at = Some(self.drawn_at);
            buffer.present()
        } else {
            buffer.present_with_damage(&damage)
        };
    }

    /// Called after the window or the size of the letters changed.
    pub fn fit_grid(&mut self) {
        let pixels = self.window.inner_size();
        // A minimized window reports zero: keep the shell's size.
        if pixels.width == 0 || pixels.height == 0 {
            return;
        }
        platform::set_opacity(&self.window, OPACITY);
        self.resize_at =
            (grid_for(&self.painter, pixels) != self.size).then(|| Instant::now() + RESIZE_TIME);
        self.screen_changed = true;
        self.show_whole();
    }

    fn resize_grid(&mut self) {
        let pixels = self.window.inner_size();
        if pixels.width == 0 || pixels.height == 0 {
            return;
        }
        self.size = grid_for(&self.painter, pixels);
        self.engine.resize(self.size);
        self.redraw_soon();
    }

    pub fn set_focus(&mut self, focused: bool) {
        self.focused = focused;
        if !focused {
            self.hovered = None;
            self.selecting = false;
            self.autoscroll = None;
        }
        platform::set_opacity(&self.window, OPACITY);
        if self.engine.modes().focus_events {
            let report: &[u8] = if focused { b"\x1b[I" } else { b"\x1b[O" };
            self.engine.input(report.to_vec());
        }
        self.redraw_soon();
        self.whole_at = None;
    }

    pub fn scroll(&mut self, to: Scroll) {
        self.engine.scroll(to);
        self.scroll_marker_until = Some(Instant::now() + SCROLL_MARKER_TIME);
        self.redraw_soon();
    }

    /// Starts, keeps or stops the scrolling of a dragged selection.
    pub fn set_autoscroll(&mut self, lines: i32) {
        self.autoscroll = match (lines, self.autoscroll) {
            (0, _) => None,
            (_, Some((_, due))) => Some((lines, due)),
            (_, None) => Some((lines, Instant::now())),
        };
    }

    pub fn zoom(&mut self, steps: i32) {
        self.painter.zoom(steps);
        self.fit_grid();
    }

    pub fn toggle_donut(&mut self) {
        self.donut = match self.donut {
            Some(_) => None,
            None => {
                let mut donut = Donut::new(DONUT_SIZE.0, DONUT_SIZE.1);
                donut.render(self.donut_started.elapsed().as_secs_f32());
                Some(donut)
            }
        };
        self.redraw_soon();
    }

    /// It rests while nobody is looking.
    fn donut_is_turning(&self) -> bool {
        self.donut.is_some()
            && !self.full_screen
            && (self.focused || self.donut_options.always)
            && self.window.is_minimized() != Some(true)
    }

    pub fn toggle_maximized(&self) {
        self.window.set_maximized(!self.window.is_maximized());
    }
}

/// Windows names the console after the shell's file path: show the terminal's name instead.
fn window_title(title: Option<&str>) -> &str {
    match title {
        Some(title) if !title.to_ascii_lowercase().ends_with(".exe") && !title.is_empty() => title,
        _ => TITLE,
    }
}

fn grid_for(painter: &Painter, pixels: PhysicalSize<u32>) -> Size {
    let (cols, rows) = painter.grid_size(pixels.width, pixels.height);
    let (cell_width, cell_height) = painter.cell_size();
    Size {
        cols,
        rows,
        cell_width,
        cell_height,
    }
}

/// Rows that touch are sent to the screen as one block: one large copy costs less
/// than many small ones.
fn join_rows(damage: &mut Vec<Rect>) {
    damage.dedup_by(|row, block| {
        let touching = row.y == block.y + block.height;
        if touching {
            let right = (block.x + block.width).max(row.x + row.width);
            block.x = block.x.min(row.x);
            block.width = right - block.x;
            block.height += row.height;
        }
        touching
    });
}

fn damage_rect(rect: &Rect) -> Option<softbuffer::Rect> {
    Some(softbuffer::Rect {
        x: u32::try_from(rect.x).ok()?,
        y: u32::try_from(rect.y).ok()?,
        width: NonZeroU32::new(u32::try_from(rect.width).ok()?)?,
        height: NonZeroU32::new(u32::try_from(rect.height).ok()?)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_that_touch_become_one_block() {
        let mut damage = vec![
            Rect::new(10, 0, 20, 16),
            Rect::new(5, 16, 10, 16),
            Rect::new(0, 64, 8, 16),
        ];
        join_rows(&mut damage);
        assert_eq!(damage.len(), 2);
        assert_eq!(
            (damage[0].x, damage[0].width, damage[0].height),
            (5, 25, 32)
        );
        assert_eq!(damage[1].y, 64);
    }

    #[test]
    fn shell_paths_are_not_used_as_titles() {
        assert_eq!(window_title(Some(r"C:\Windows\powershell.EXE")), TITLE);
        assert_eq!(window_title(Some("vim notes.txt")), "vim notes.txt");
        assert_eq!(window_title(None), TITLE);
    }
}
