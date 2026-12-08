# neuralterm

just a terminal with a bunch of things to work with, it's nice tho. and fast.

[Português](README.pt-BR.md) · [Tutorial](docs/TUTORIAL.md) · [Dependencies](docs/DEPENDENCIES.md)

![neuralterm opening with nfetch and the spinning donut](docs/screenshots/fetch.png)

neuralterm is a native terminal emulator written in Rust. It runs your own shell inside a
pseudoterminal and draws the text itself, on the CPU, repainting only what changed. No web view,
no Electron, no new shell language.

> Early version. Developed and tested on Windows 11.

## Install

Windows 10 (1809) or newer, 64-bit. Paste this into PowerShell:

```powershell
irm https://raw.githubusercontent.com/ArthurEnsolarado/neuralterm/main/install.ps1 | iex
```

It downloads the latest [release](https://github.com/ArthurEnsolarado/neuralterm/releases/latest),
checks it, and adds neuralterm to the Start menu. No administrator rights, and nothing else to install.
Run it again to update (with neuralterm closed). Remove it in Windows Settings, under installed apps.

You can also download the zip from the releases page and run `neuralterm.exe` from any folder. The
programs are not digitally signed, so Windows may warn you about a zip downloaded with a browser.

## Features

**Terminal**

- Your shell: PowerShell 7, then Windows PowerShell, then `cmd` on Windows; `$SHELL` on Linux.
- Any program: `neuralterm -e <program> [args...]`.
- 16, 256 and 24-bit colors; bold, italic, underline, strikeout, dim and inverse.
- 10,000 lines of history, line reflow on resize, full-screen programs.
- Selection by character, word or line; dragging past the top or bottom scrolls and keeps selecting.
- Ctrl+C copies the selection, or interrupts when nothing is selected; Ctrl+V and right-click paste.
- Zoom with Ctrl+mouse wheel.
- Mouse support for programs that ask for it. Hold Shift to select instead.
- Clickable hyperlinks (Ctrl+click), window title set by programs.
- Programs cannot read or change your clipboard on their own.

**Window**

- Borderless dark window, slightly see-through with rounded corners on Windows.
- Minimize, maximize and close buttons, and its own `$>` icon on Windows.
- Box drawing, block and prompt arrow characters are drawn by code, so they join without gaps.
- Fallback fonts for symbols and East Asian text.

**Extras**

- `nfetch`: a summary of your machine next to the logo, shown when the terminal opens.
- A spinning 3D donut in the corner, after the famous `donut.c`. Ctrl+Shift+D turns it off, and the
  `donut` command shows a big one.
- In PowerShell, Tab opens a menu with every possible completion.
- Its own [commands](#commands). `nhelp` lists them.

**Light**

- Sleeps until a key, shell output or a window event arrives.
- Built-in measurement: `ne-bench`.

## Using it

| To | Do this |
|---|---|
| Move the window | Drag the empty strip at the top, or Alt+drag anywhere |
| Maximize / restore | Double-click the top strip, the square button, or Ctrl+Shift+Enter |
| Resize | Drag any edge or corner |
| Minimize | The line button, or Ctrl+Shift+M |
| Close | The cross button, Ctrl+Shift+W, or `exit` |
| New window | Ctrl+Shift+N |
| Copy | Select, then Ctrl+C, Ctrl+Shift+C or right-click |
| Paste | Ctrl+V, Ctrl+Shift+V, Shift+Insert or right-click |
| Bigger / smaller text | Ctrl+mouse wheel, or Ctrl+= and Ctrl+- (Ctrl+0 resets) |
| Show / hide the donut | Ctrl+Shift+D |
| Scroll history | Mouse wheel, Shift+PageUp/PageDown/Home/End |
| Select a word / a line | Double / triple click |
| Open a link | Ctrl+click |

## Commands

neuralterm adds these to your shell:

| Type | What happens |
|---|---|
| `nhelp` | Lists the commands and shortcuts |
| `nfetch` or `ne-fetch` | Shows the summary of your machine again |
| `donut` or `ne-donut` | The donut filling the window. Any key leaves |
| `ne-render` | Shows colors, text styles, lines and symbols |
| `ne-vt` | Shows what the terminal engine supports, and the window size |
| `ne-pty` | Shows how the window is joined to your shell |
| `ne-bench` or `nbench` | Measures memory, CPU and drawing time. Takes a few minutes and opens windows |
| `neuralterm` | Opens another window |

Everything else you type is answered by your shell (`dir`, `cd`, `git`...).

## What it does not do

- No configuration file: colors, font, starting size and shortcuts are built in.
- It is a terminal, not a shell: commands are run by PowerShell, `cmd`, bash or whatever you use.
- Gray command suggestions while typing come from the shell (PowerShell 7 has them).
- No search in the history.
- On Windows, after resizing, a few lines may appear twice in the history.
- No ligatures. Accents stored as separate combining characters are not drawn.
- Emoji are drawn in one color.
- Curly, double and dotted underlines look like a plain one. The cursor is always a block.
- Transparency is Windows only.
- Linux is built and tested by CI, but has not been tried on a desktop.

## Build from source

You need [Rust](https://rustup.rs) (1.95 or newer). On Windows you also need the Visual Studio
Build Tools with the "Desktop development with C++" workload.

```sh
git clone https://github.com/ArthurEnsolarado/neuralterm.git
cd neuralterm
cargo build --release
```

Then run `target/release/neuralterm` (`neuralterm.exe` on Windows). The
[tutorial](docs/TUTORIAL.md#3-get-the-code-and-run-it) shows how to add it to the Windows Start menu.

The [tutorial](docs/TUTORIAL.md) walks through installation, use and how it works inside.

## Screenshots

| Tab completion | History and selection |
|---|---|
| ![Tab menu](docs/screenshots/typing.png) | ![History](docs/screenshots/history.png) |

![Colors, text attributes and box drawing](docs/screenshots/colors.png)

## Inside the source code

For people changing neuralterm. These are the folders of code under `crates/`. Several of the
[commands](#commands) are named after them.

| Part | Role |
|---|---|
| `neuralterm` | The program: window, keyboard, mouse, clipboard |
| `ne-vt` | Terminal engine, behind the `VtEngine` trait |
| `ne-pty` | Starts the shell inside a pseudoterminal |
| `ne-render` | Paints the grid of characters into a pixel buffer |
| `ne-fetch` | The `nfetch` program |
| `ne-donut` | The spinning donut |
| `ne-tools` | The `nhelp`, `donut`, `ne-render`, `ne-vt` and `ne-pty` commands |
| `ne-bench` | Measures memory, CPU and drawing time |
