// No extra console window next to the terminal on Windows release builds.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod keys;

use std::sync::Arc;

use ne_render::{Frame, Renderer};
use ne_vt::{AlacrittyEngine, Command, Screen, Size, VtEngine, VtEvent};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::ModifiersState;
use winit::window::{Window, WindowId};

struct Terminal {
    window: Arc<Window>,
    renderer: Renderer,
    engine: AlacrittyEngine,
    screen: Screen,
    size: Size,
}

impl Terminal {
    fn open(
        event_loop: &ActiveEventLoop,
        command: &Command,
        proxy: EventLoopProxy<()>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let attributes = Window::default_attributes()
            .with_title("neuralterm")
            .with_inner_size(LogicalSize::new(900.0, 540.0))
            .with_visible(false);
        let window = Arc::new(event_loop.create_window(attributes)?);
        let pixels = window.inner_size();
        let renderer = Renderer::new(
            window.clone(),
            pixels.width,
            pixels.height,
            window.scale_factor(),
        )?;
        let size = grid_of(&renderer);
        let engine = AlacrittyEngine::spawn(command, size, move || {
            let _ = proxy.send_event(());
        })?;

        let mut terminal = Self {
            window,
            renderer,
            engine,
            screen: Screen::default(),
            size,
        };
        // Draw before showing the window, to avoid a white flash.
        terminal.draw();
        terminal.window.set_visible(true);
        terminal.window.request_redraw();
        Ok(terminal)
    }

    fn draw(&mut self) {
        self.engine.snapshot(&mut self.screen);
        let drawn = self.renderer.draw(&Frame {
            cells: &self.screen.cells,
            cols: self.screen.cols,
            cursor: self.screen.cursor,
        });
        if !drawn {
            self.window.request_redraw();
        }
    }

    fn fit_grid(&mut self) {
        let size = grid_of(&self.renderer);
        if size != self.size {
            self.size = size;
            self.engine.resize(size);
        }
        self.window.request_redraw();
    }
}

fn grid_of(renderer: &Renderer) -> Size {
    let (cols, rows) = renderer.grid_size();
    let (cell_width, cell_height) = renderer.cell_size();
    Size {
        cols,
        rows,
        cell_width,
        cell_height,
    }
}

struct App {
    command: Command,
    proxy: EventLoopProxy<()>,
    modifiers: ModifiersState,
    terminal: Option<Terminal>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.terminal.is_some() {
            return;
        }
        match Terminal::open(event_loop, &self.command, self.proxy.clone()) {
            Ok(terminal) => self.terminal = Some(terminal),
            Err(error) => {
                eprintln!("neuralterm: {error}");
                event_loop.exit();
            }
        }
    }

    // Sent by the IO thread when the terminal has news.
    fn user_event(&mut self, event_loop: &ActiveEventLoop, (): ()) {
        let Some(terminal) = &mut self.terminal else {
            return;
        };
        while let Some(event) = terminal.engine.next_event() {
            match event {
                VtEvent::Redraw => terminal.window.request_redraw(),
                VtEvent::Exit => event_loop.exit(),
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(terminal) = &mut self.terminal else {
            return;
        };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => terminal.draw(),
            WindowEvent::Occluded(false) => terminal.window.request_redraw(),
            WindowEvent::Resized(pixels) => {
                terminal.renderer.resize(pixels.width, pixels.height);
                // A minimized window reports zero: keep the shell's size.
                if pixels.width > 0 && pixels.height > 0 {
                    terminal.fit_grid();
                }
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                terminal.renderer.set_scale(scale_factor);
                terminal.fit_grid();
            }
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers = modifiers.state(),
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let bytes = keys::encode(
                    &event.logical_key,
                    event.text.as_deref(),
                    self.modifiers,
                    terminal.engine.app_cursor(),
                );
                if let Some(bytes) = bytes {
                    terminal.engine.input(bytes);
                }
            }
            _ => {}
        }
    }
}

/// `neuralterm [-e <program> [args...]]`
fn command_from_args(mut args: impl Iterator<Item = String>) -> Command {
    if args.next().as_deref() == Some("-e")
        && let Some(program) = args.next()
    {
        return Command {
            program,
            args: args.collect(),
        };
    }
    ne_vt::default_shell()
}

fn main() -> Result<(), winit::error::EventLoopError> {
    let event_loop = EventLoop::with_user_event().build()?;
    // Sleep until something real happens: no polling.
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = App {
        command: command_from_args(std::env::args().skip(1)),
        proxy: event_loop.create_proxy(),
        modifiers: ModifiersState::empty(),
        terminal: None,
    };
    event_loop.run_app(&mut app)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Command {
        command_from_args(args.iter().map(|arg| (*arg).to_owned()))
    }

    #[test]
    fn dash_e_picks_the_program() {
        let command = parse(&["-e", "cmd.exe", "/k"]);
        assert_eq!(command.program, "cmd.exe");
        assert_eq!(command.args, ["/k"]);
    }

    #[test]
    fn without_dash_e_runs_the_shell() {
        assert_eq!(parse(&[]), ne_vt::default_shell());
    }
}
