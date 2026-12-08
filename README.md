# neuralterm

just a terminal with a bunch of things to work with, it's nice tho. and fast.

[Português](README.pt-BR.md) · [Tutorial](docs/TUTORIAL.md) · [Dependencies](docs/DEPENDENCIES.md)

![Typing a command in neuralterm](docs/screenshots/typing.png)

neuralterm is a native terminal emulator written in Rust. It runs your own shell inside a
pseudoterminal and draws the text with the GPU. No web view, no Electron, no new shell language.

> Early version: you can run a shell and type in it. It is not ready to replace your daily terminal.

## Features

- **Your shell**: PowerShell 7, then Windows PowerShell, then `cmd` on Windows; `$SHELL` on Linux.
- **Any program**: `neuralterm -e <program> [args...]`.
- **GPU text**: DirectX 12 on Windows, Vulkan on Linux, with a glyph atlas.
- **Proven terminal engine**: escape sequences, screen state and line reflow by
  [`alacritty_terminal`](https://crates.io/crates/alacritty_terminal).
- **Keyboard**: text, arrows, Home/End, Page Up/Down, F1 to F12, Ctrl and Alt combinations.
- **Quiet when idle**: it sleeps until a key, shell output or a window event arrives.
- **Built-in measurement**: `ne-bench` reports idle memory, CPU and binary size.

## What it does not do

- Text is drawn in a single color.
- No scrolling back through history.
- No selection, copy, paste or mouse support.
- No font fallback: a character missing from the system font shows as a box.
- No configuration file. The window title is fixed.
- Developed and tested on Windows 11. Linux is built by CI but has not been tried on a desktop.

## Build and run

You need [Rust](https://rustup.rs) (1.95 or newer). On Windows you also need the Visual Studio
Build Tools with the "Desktop development with C++" workload.

```sh
git clone https://github.com/ArthurEnsolarado/neuralterm.git
cd neuralterm
cargo run --release -p neuralterm
```

The [tutorial](docs/TUTORIAL.md) walks through installation, use and how it works inside.

## Screenshots

| Typing a command | Unicode and box drawing |
|---|---|
| ![Typing](docs/screenshots/typing.png) | ![Unicode](docs/screenshots/unicode.png) |

## Layout

| Crate | Role |
|---|---|
| `neuralterm` | The program: window, keyboard, command line |
| `ne-vt` | Terminal engine, behind the `VtEngine` trait |
| `ne-pty` | Starts the shell inside a pseudoterminal |
| `ne-render` | Draws the grid of characters on the GPU |
| `ne-bench` | Measures a running neuralterm |
