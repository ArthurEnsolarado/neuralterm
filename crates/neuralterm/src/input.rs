//! What the keyboard and the mouse do.

use std::time::Instant;

use ne_render::Button;
use ne_vt::{Modes, MouseReporting, Scroll, SelectKind, VtEngine};
use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, KeyEvent, MouseButton, MouseScrollDelta};
use winit::window::{CursorIcon, ResizeDirection};

use crate::keys::{self, Shortcut};
use crate::mouse::{self, Action};
use crate::platform;
use crate::terminal::Terminal;

/// Width of the invisible resize border, in logical pixels.
const RESIZE_MARGIN: f64 = 6.0;

/// What is under the mouse.
enum Target {
    Button(Button),
    Edge(ResizeDirection),
    /// The strip above the text, which moves the window.
    Strip,
    Grid,
}

impl Terminal {
    /// Returns `false` when the user asked to close the window.
    pub fn key(&mut self, event: &KeyEvent) -> bool {
        if event.state != ElementState::Pressed {
            return true;
        }
        let modes = self.engine.modes();
        if let Some(shortcut) = keys::shortcut(&event.logical_key, self.modifiers) {
            let scrolls = matches!(
                shortcut,
                Shortcut::ScrollPageUp
                    | Shortcut::ScrollPageDown
                    | Shortcut::ScrollTop
                    | Shortcut::ScrollBottom
            );
            // Full-screen programs have no history, so those keys are theirs.
            if !(scrolls && modes.alt_screen) {
                return self.run(shortcut);
            }
        }
        let bytes = keys::encode(
            &event.logical_key,
            event.text.as_deref(),
            self.modifiers,
            modes.app_cursor,
        );
        if let Some(bytes) = bytes {
            self.type_bytes(bytes);
        }
        true
    }

    /// Sends what the user typed, going back to the live screen first.
    fn type_bytes(&mut self, bytes: Vec<u8>) {
        self.engine.select_clear();
        self.engine.scroll(Scroll::Bottom);
        self.engine.input(bytes);
        self.redraw_soon();
    }

    fn run(&mut self, shortcut: Shortcut) -> bool {
        match shortcut {
            Shortcut::Copy => self.copy(),
            Shortcut::Paste => self.paste(),
            Shortcut::NewWindow => open_window(),
            Shortcut::Close => return false,
            Shortcut::Minimize => self.window.set_minimized(true),
            Shortcut::Maximize => self.toggle_maximized(),
            Shortcut::ScrollPageUp => self.scroll(Scroll::PageUp),
            Shortcut::ScrollPageDown => self.scroll(Scroll::PageDown),
            Shortcut::ScrollTop => self.scroll(Scroll::Top),
            Shortcut::ScrollBottom => self.scroll(Scroll::Bottom),
        }
        true
    }

    fn clipboard(&mut self) -> Option<&mut arboard::Clipboard> {
        if self.clipboard.is_none() {
            self.clipboard = arboard::Clipboard::new().ok();
        }
        self.clipboard.as_mut()
    }

    fn copy(&mut self) {
        let Some(text) = self.engine.selection_text().filter(|text| !text.is_empty()) else {
            return;
        };
        if let Some(clipboard) = self.clipboard() {
            // The clipboard may be held by another program; the user can try again.
            let _ = clipboard.set_text(text);
        }
    }

    fn paste(&mut self) {
        let Some(text) = self.clipboard().and_then(|c| c.get_text().ok()) else {
            return;
        };
        let bytes = keys::paste(&text, self.engine.modes().bracketed_paste);
        self.type_bytes(bytes);
    }

    fn target(&self) -> Target {
        let PhysicalPosition { x, y } = self.pointer;
        let size = self.window.inner_size();
        if let Some(button) = self.painter.button_at(x, y, size.width) {
            return Target::Button(button);
        }
        let margin = RESIZE_MARGIN * self.window.scale_factor();
        if !self.window.is_maximized()
            && let Some(edge) = mouse::resize_edge((x, y), (size.width, size.height), margin)
        {
            return Target::Edge(edge);
        }
        if y < f64::from(self.painter.top_padding()) {
            Target::Strip
        } else {
            Target::Grid
        }
    }

    fn cell(&self) -> (usize, usize, bool) {
        self.painter.cell_at(
            self.pointer.x,
            self.pointer.y,
            self.screen.cols,
            self.screen.rows,
        )
    }

    /// The program gets the mouse when it asked for it, unless Shift is held.
    fn reporting(&self, modes: Modes) -> bool {
        modes.mouse != MouseReporting::Off && !self.modifiers.shift_key()
    }

    fn report(&self, button: u8, action: Action, modes: Modes) {
        let (col, row, _) = self.cell();
        if let Some(bytes) =
            mouse::report(button, action, (col, row), self.modifiers, modes.sgr_mouse)
        {
            self.engine.input(bytes);
        }
    }

    pub fn pointer_moved(&mut self, position: PhysicalPosition<f64>) {
        self.pointer = position;
        let target = self.target();
        let modes = self.engine.modes();
        let (col, row, right_half) = self.cell();

        let hovered = match target {
            Target::Button(button) => Some(button),
            _ => None,
        };
        if hovered != self.hovered {
            self.hovered = hovered;
            self.redraw_soon();
        }
        self.window.set_cursor(match target {
            Target::Edge(edge) => CursorIcon::from(edge),
            Target::Grid if !self.reporting(modes) => CursorIcon::Text,
            _ => CursorIcon::Default,
        });

        if self.selecting {
            self.engine.select_update((col, row), right_half);
            self.redraw_soon();
        } else if self.reporting(modes) && self.reported_cell != Some((col, row)) {
            let button = self.reported_button;
            let wanted = match modes.mouse {
                MouseReporting::Motion => button.is_some() || matches!(target, Target::Grid),
                MouseReporting::Drag => button.is_some(),
                _ => false,
            };
            if wanted {
                self.reported_cell = Some((col, row));
                self.report(button.unwrap_or(mouse::NONE), Action::Move, modes);
            }
        }
    }

    pub fn pointer_left(&mut self) {
        if self.hovered.take().is_some() {
            self.redraw_soon();
        }
    }

    /// Returns `false` when the close button was clicked.
    pub fn mouse_button(&mut self, button: MouseButton, state: ElementState) -> bool {
        let code = match button {
            MouseButton::Left => mouse::LEFT,
            MouseButton::Middle => mouse::MIDDLE,
            MouseButton::Right => mouse::RIGHT,
            _ => return true,
        };
        let modes = self.engine.modes();

        if state == ElementState::Released {
            if button == MouseButton::Left {
                self.selecting = false;
            }
            if self.reported_button == Some(code) {
                self.reported_button = None;
                self.report(code, Action::Release, modes);
            }
            return true;
        }

        let target = self.target();
        let left = button == MouseButton::Left;
        let (col, row, right_half) = self.cell();
        match target {
            Target::Button(clicked) if left => match clicked {
                Button::Close => return false,
                Button::Maximize => self.toggle_maximized(),
                Button::Minimize => self.window.set_minimized(true),
            },
            // These fail only if the button is no longer down, and then nothing is lost.
            Target::Edge(edge) if left => {
                let _ = self.window.drag_resize_window(edge);
            }
            _ if left && self.modifiers.alt_key() => {
                let _ = self.window.drag_window();
            }
            Target::Strip if left => {
                if self.strip_clicks.press((0, 0), Instant::now()) == 2 {
                    self.toggle_maximized();
                } else {
                    let _ = self.window.drag_window();
                }
            }
            Target::Grid => {
                if left
                    && self.modifiers.control_key()
                    && let Some(link) = self.engine.link_at(col, row)
                {
                    platform::open_link(&link);
                } else if self.reporting(modes) {
                    self.reported_button = Some(code);
                    self.reported_cell = Some((col, row));
                    self.report(code, Action::Press, modes);
                } else if left {
                    let kind = match self.clicks.press((col, row), Instant::now()) {
                        2 => SelectKind::Word,
                        3 => SelectKind::Line,
                        _ => SelectKind::Characters,
                    };
                    self.engine.select_start((col, row), right_half, kind);
                    self.selecting = true;
                    self.redraw_soon();
                }
            }
            _ => {}
        }
        true
    }

    pub fn wheel(&mut self, delta: MouseScrollDelta) {
        // Lines per notch of a wheel; touchpads report pixels.
        self.wheel += match delta {
            MouseScrollDelta::LineDelta(_, y) => f64::from(y) * 3.0,
            MouseScrollDelta::PixelDelta(position) => {
                position.y / f64::from(self.painter.cell_size().1)
            }
        };
        let lines = self.wheel.trunc() as i32;
        if lines == 0 {
            return;
        }
        self.wheel -= f64::from(lines);

        let modes = self.engine.modes();
        let count = lines.unsigned_abs().min(100);
        if self.reporting(modes) {
            let button = if lines > 0 {
                mouse::WHEEL_UP
            } else {
                mouse::WHEEL_DOWN
            };
            for _ in 0..count {
                self.report(button, Action::Press, modes);
            }
        } else if modes.alt_screen && modes.alternate_scroll && !self.modifiers.shift_key() {
            // Pagers have no mouse support: scroll them with the arrows.
            let arrow: &[u8] = match (lines > 0, modes.app_cursor) {
                (true, true) => b"\x1bOA",
                (true, false) => b"\x1b[A",
                (false, true) => b"\x1bOB",
                (false, false) => b"\x1b[B",
            };
            self.engine.input(arrow.repeat(count as usize));
        } else {
            self.scroll(Scroll::Lines(lines));
            if self.selecting {
                let (col, row, right_half) = self.cell();
                self.engine.select_update((col, row), right_half);
            }
        }
    }
}

/// Opens another terminal as a separate process.
fn open_window() {
    if let Ok(exe) = std::env::current_exe() {
        // If it cannot start there is nothing useful to do from here.
        let _ = std::process::Command::new(exe).spawn();
    }
}
