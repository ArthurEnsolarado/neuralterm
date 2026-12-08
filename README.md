# neuralterm

just a terminal with a bunch of things to work with, it's nice tho. and fast.

[Português](README.pt-BR.md) · [Tutorial](docs/TUTORIAL.md) · [Dependencies](docs/DEPENDENCIES.md)

![Colors, text attributes and box drawing in neuralterm](docs/screenshots/colors.png)

neuralterm is a native terminal emulator written in Rust. It runs your own shell inside a
pseudoterminal and draws the text itself, on the CPU, repainting only what changed. No web view,
no Electron, no new shell language.

> Early version. Developed and tested on Windows 11.

## Features

**Terminal**

- Your shell: PowerShell 7, then Windows PowerShell, then `cmd` on Windows; `$SHELL` on Linux.
- Any program: `neuralterm -e <program> [args...]`.
- 16, 256 and 24-bit colors; bold, italic, underline, strikeout, dim and inverse.
- 10,000 lines of history, line reflow on resize, full-screen programs.
- Selection by character, word or line; copy and paste, with bracketed paste.
- Mouse support for programs that ask for it. Hold Shift to select instead.
- Clickable hyperlinks (Ctrl+click), window title set by programs.
- Programs cannot read or change your clipboard on their own.

**Window**

- Borderless dark window, slightly see-through with rounded corners on Windows.
- Three dot buttons that light up on hover.
- Box drawing, block and prompt arrow characters are drawn by code, so they join without gaps.
- Fallback fonts for symbols and East Asian text.

**Light**

- Sleeps until a key, shell output or a window event arrives.
- Built-in measurement: `ne-bench`.

## Using it

| To | Do this |
|---|---|
| Move the window | Drag the empty strip at the top, or Alt+drag anywhere |
| Maximize / restore | Double-click the top strip, the middle dot, or Ctrl+Shift+Enter |
| Resize | Drag any edge or corner |
| Minimize | Left dot, or Ctrl+Shift+M |
| Close | Right dot, Ctrl+Shift+W, or `exit` |
| New window | Ctrl+Shift+N |
| Copy / paste | Ctrl+Shift+C / Ctrl+Shift+V (or Shift+Insert) |
| Scroll history | Mouse wheel, Shift+PageUp/PageDown/Home/End |
| Select a word / a line | Double / triple click |
| Open a link | Ctrl+click |

## What it does not do

- No configuration file: colors, font, size and shortcuts are built in.
- No search in the history.
- No ligatures. Accents stored as separate combining characters are not drawn.
- Emoji are drawn in one color.
- Curly, double and dotted underlines look like a plain one. The cursor is always a block.
- Transparency is Windows only.
- Linux is built and tested by CI, but has not been tried on a desktop.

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

| Typing commands | History and selection |
|---|---|
| ![Typing](docs/screenshots/typing.png) | ![History](docs/screenshots/history.png) |

## Layout

| Crate | Role |
|---|---|
| `neuralterm` | The program: window, keyboard, mouse, clipboard |
| `ne-vt` | Terminal engine, behind the `VtEngine` trait |
| `ne-pty` | Starts the shell inside a pseudoterminal |
| `ne-render` | Paints the grid of characters into a pixel buffer |
| `ne-bench` | Measures memory, CPU and drawing time |
