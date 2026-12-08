// No extra console window next to the terminal on Windows release builds.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod input;
mod keys;
mod mouse;
mod platform;
mod startup;
mod terminal;

use std::time::Instant;

use startup::Options;
use terminal::Terminal;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::WindowId;

struct App {
    options: Options,
    proxy: EventLoopProxy<()>,
    terminal: Option<Terminal>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.terminal.is_some() {
            return;
        }
        let Options { command, donut } = &self.options;
        match Terminal::open(event_loop, command, *donut, self.proxy.clone()) {
            Ok(terminal) => self.terminal = Some(terminal),
            Err(error) => {
                eprintln!("neuralterm: {error}");
                event_loop.exit();
            }
        }
    }

    // Sent by the IO thread when the terminal has news.
    fn user_event(&mut self, event_loop: &ActiveEventLoop, (): ()) {
        if let Some(terminal) = &mut self.terminal
            && !terminal.process_events()
        {
            event_loop.exit();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(terminal) = &mut self.terminal else {
            return;
        };
        let keep_open = match event {
            WindowEvent::CloseRequested => false,
            WindowEvent::RedrawRequested => {
                terminal.draw();
                true
            }
            WindowEvent::Occluded(false) => {
                terminal.window.request_redraw();
                true
            }
            WindowEvent::Resized(_) => {
                terminal.fit_grid();
                true
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                terminal.painter.set_scale(scale_factor);
                terminal.fit_grid();
                true
            }
            WindowEvent::Focused(focused) => {
                terminal.set_focus(focused);
                true
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                terminal.modifiers = modifiers.state();
                true
            }
            // Synthetic presses are keys already held when the window gets focus,
            // like the Tab of Alt+Tab: they were not typed here.
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } => terminal.key(&event),
            WindowEvent::CursorMoved { position, .. } => {
                terminal.pointer_moved(position);
                true
            }
            WindowEvent::CursorLeft { .. } => {
                terminal.pointer_left();
                true
            }
            WindowEvent::MouseInput { state, button, .. } => terminal.mouse_button(button, state),
            WindowEvent::MouseWheel { delta, .. } => {
                terminal.wheel(delta);
                true
            }
            _ => true,
        };
        if !keep_open {
            event_loop.exit();
        }
    }

    // Sleep until something real happens, or until a short effect has to end.
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let wake = self
            .terminal
            .as_mut()
            .and_then(|terminal| terminal.tick(Instant::now()));
        event_loop.set_control_flow(wake.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }
}

fn main() -> Result<(), winit::error::EventLoopError> {
    startup::leave_system_folder();
    let mut options = startup::options(std::env::args().skip(1));
    startup::add_to_path(&mut options.command);

    let event_loop = EventLoop::with_user_event().build()?;
    let mut app = App {
        options,
        proxy: event_loop.create_proxy(),
        terminal: None,
    };
    event_loop.run_app(&mut app)
}
