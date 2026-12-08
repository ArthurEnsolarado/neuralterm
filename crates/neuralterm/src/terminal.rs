//! One window and the shell running in it.

use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ne_render::{Button, Chrome, Overlay, Painter, Rect};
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
const BELL_TIME: Duration = Duration::from_millis(120);
const SCROLL_MARKER_TIME: Duration = Duration::from_millis(900);
/// Output floods are drawn at most this often.
const FRAME_TIME: Duration = Duration::from_millis(8);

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
    drawn_at: Instant,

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
}

impl Terminal {
    pub fn open(
        event_loop: &ActiveEventLoop,
        command: &Command,
        proxy: EventLoopProxy<()>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let attributes = Window::default_attributes()
            .with_title(TITLE)
            .with_decorations(false)
            .with_visible(false);
        let window = Arc::new(event_loop.create_window(platform::decorate(attributes, BORDER))?);

        let painter = Painter::new(window.scale_factor(), Chrome::NEURAL_DARK)?;
        let (width, height) = painter.window_size(INITIAL_GRID.0, INITIAL_GRID.1);
        let _ = window.request_inner_size(PhysicalSize::new(width, height));
        platform::set_opacity(&window, OPACITY);

        let context = softbuffer::Context::new(window.clone())?;
        let surface = softbuffer::Surface::new(&context, window.clone())?;
        let size = grid_for(&painter, window.inner_size());
        let engine = AlacrittyEngine::spawn(command, size, Palette::NEURAL_DARK, move || {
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
            drawn_at: Instant::now(),
            modifiers: ModifiersState::empty(),
            pointer: PhysicalPosition::new(0.0, 0.0),
            clicks: Clicks::default(),
            strip_clicks: Clicks::default(),
            selecting: false,
            reported_button: None,
            reported_cell: None,
            wheel: 0.0,
            clipboard: None,
        };
        // Draw before showing the window, to avoid a white flash.
        terminal.draw();
        terminal.window.set_visible(true);
        terminal.window.request_redraw();
        Ok(terminal)
    }

    /// Handles what the IO thread reported. Returns `false` when the program ended.
    pub fn process_events(&mut self) -> bool {
        while let Some(event) = self.engine.next_event() {
            match event {
                VtEvent::Redraw => self.dirty = true,
                VtEvent::Title(title) => {
                    self.window.set_title(title.as_deref().unwrap_or(TITLE));
                }
                VtEvent::Bell => {
                    self.bell_until = Some(Instant::now() + BELL_TIME);
                    platform::set_border(&self.window, BELL_BORDER);
                    self.dirty = true;
                }
                VtEvent::Exit => return false,
            }
        }
        true
    }

    pub fn redraw_soon(&mut self) {
        self.dirty = true;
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

        let mut wake = [self.bell_until, self.scroll_marker_until]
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
        // A failure here is passing (a display change, say): the next event draws again.
        if self.surface.resize(width, height).is_err() {
            return;
        }
        let Ok(mut buffer) = self.surface.buffer_mut() else {
            return;
        };

        self.engine.snapshot(&mut self.screen);
        let overlay = Overlay {
            focused: self.focused,
            hovered: self.hovered,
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
            &self.screen,
            overlay,
            keep,
            &mut self.damage,
        );
        self.drawn_at = Instant::now();

        let damage: Vec<softbuffer::Rect> = self.damage.iter().filter_map(damage_rect).collect();
        // Nothing changed but the system asked for a redraw: show the whole frame.
        let _ = if damage.is_empty() {
            buffer.present()
        } else {
            buffer.present_with_damage(&damage)
        };
    }

    /// Matches the grid to the window after a resize or a change of display scale.
    pub fn fit_grid(&mut self) {
        let pixels = self.window.inner_size();
        // A minimized window reports zero: keep the shell's size.
        if pixels.width == 0 || pixels.height == 0 {
            return;
        }
        platform::set_opacity(&self.window, OPACITY);
        let size = grid_for(&self.painter, pixels);
        if size != self.size {
            self.size = size;
            self.engine.resize(size);
        }
        self.window.request_redraw();
    }

    pub fn set_focus(&mut self, focused: bool) {
        self.focused = focused;
        if !focused {
            self.hovered = None;
        }
        platform::set_opacity(&self.window, OPACITY);
        if self.engine.modes().focus_events {
            let report: &[u8] = if focused { b"\x1b[I" } else { b"\x1b[O" };
            self.engine.input(report.to_vec());
        }
        self.redraw_soon();
    }

    pub fn scroll(&mut self, to: Scroll) {
        self.engine.scroll(to);
        self.scroll_marker_until = Some(Instant::now() + SCROLL_MARKER_TIME);
        self.redraw_soon();
    }

    pub fn toggle_maximized(&self) {
        self.window.set_maximized(!self.window.is_maximized());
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

fn damage_rect(rect: &Rect) -> Option<softbuffer::Rect> {
    Some(softbuffer::Rect {
        x: u32::try_from(rect.x).ok()?,
        y: u32::try_from(rect.y).ok()?,
        width: NonZeroU32::new(u32::try_from(rect.width).ok()?)?,
        height: NonZeroU32::new(u32::try_from(rect.height).ok()?)?,
    })
}
