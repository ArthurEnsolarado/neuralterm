# neuralterm tutorial

[Português](TUTORIAL.pt-BR.md) · [Back to the README](../README.md)

## 1. A terminal is not a shell

Two different programs are involved:

- The **shell** (PowerShell, `cmd`, bash...) reads commands and runs them.
- The **terminal** is the window. It sends your keys to the shell and draws what the shell answers.

neuralterm is only the terminal.

## 2. Install the tools

### Windows

Run each line in PowerShell. Windows may ask for permission.

```powershell
winget install --id Git.Git -e
```

```powershell
winget install --id Microsoft.VisualStudio.BuildTools -e --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

```powershell
winget install --id Rustlang.Rustup -e
```

Close PowerShell and open it again, so it finds the new programs.

### Linux

Install Git, a C toolchain and [rustup](https://rustup.rs) with your distribution's tools.
You also need a monospaced font (DejaVu Sans Mono or Liberation Mono).

## 3. Get the code and run it

```sh
git clone https://github.com/ArthurEnsolarado/neuralterm.git
```

```sh
cd neuralterm
```

```sh
cargo run --release -p neuralterm
```

The first build downloads and compiles every dependency, so it takes several minutes.
Later builds only compile what changed.

The finished program is `target/release/neuralterm` (`neuralterm.exe` on Windows).

## 4. Use it

Type commands as in any terminal. Closing the window ends the shell, and `exit` closes the window.

The window has no title bar. The three dots at the top right minimize, maximize and close it.

| To | Do this |
|---|---|
| Move the window | Drag the empty strip at the top, or Alt+drag anywhere |
| Maximize / restore | Double-click the top strip, the middle dot, or Ctrl+Shift+Enter |
| Resize | Drag any edge or corner |
| Minimize / close | Ctrl+Shift+M / Ctrl+Shift+W |
| New window | Ctrl+Shift+N |
| Copy / paste | Ctrl+Shift+C / Ctrl+Shift+V (or Shift+Insert) |
| Scroll history | Mouse wheel, Shift+PageUp/PageDown/Home/End |
| Select text / a word / a line | Drag / double click / triple click |
| Open a link | Ctrl+click |

Ctrl+C alone still interrupts the running program. Typing jumps back to the bottom of the history.

When a program asks for the mouse (an editor or a file manager, for example), clicks go to it.
Hold Shift to select text instead.

![History and selection](screenshots/history.png)

To run a specific program instead of your shell:

```sh
cargo run --release -p neuralterm -- -e cmd.exe
```

Programs started inside neuralterm can detect it through these variables:

| Variable | Value |
|---|---|
| `TERM_PROGRAM` | `neuralterm` |
| `NEURALTERM` | `1` |
| `COLORTERM` | `truecolor` |
| `TERM` (Linux only) | `xterm-256color` |

### Fonts

The main font is the first one found:

- Windows: JetBrains Mono, Cascadia Mono, Consolas, Courier New.
- Linux: JetBrains Mono, DejaVu Sans Mono, Liberation Mono.

[JetBrains Mono](https://www.jetbrains.com/lp/mono/) is free. Install it and neuralterm uses it the
next time it starts. Characters the main font lacks come from other system fonts.
## 5. How it works

### From a key press to a letter on screen

```mermaid
flowchart LR
    K[Key press] --> E[neuralterm: key to bytes]
    E --> P[Pseudoterminal]
    P --> S[Shell]
    S --> P
    P --> IO[IO thread]
    IO --> V[ne-vt: parser and grid]
    V -- wake up --> UI[UI thread]
    UI --> R[ne-render: paints what changed]
    R --> W[Window]
```

1. The window receives a key press. `neuralterm/src/keys.rs` turns it into bytes: Enter becomes
   `\r`, Ctrl+C becomes byte 3, the up arrow becomes `ESC [ A`.
2. The bytes go into the **pseudoterminal**: ConPTY on Windows, `openpty` on Linux. To the shell it
   looks like a real terminal.
3. The terminal does not draw what you typed. The shell sends it back (the "echo").
4. A separate **IO thread** reads the shell's output and feeds it to the parser, which understands
   escape sequences and updates a grid of cells.
5. The IO thread wakes the window. A flood of output queues only one redraw at a time, and frames
   are drawn at most once every 8 ms.
6. The window thread copies the visible grid, with every color already resolved, and the painter
   updates the pixels.

### Drawing text

The first time a character appears, `swash` turns its font outline into a small grayscale picture,
which is kept in memory. Drawing the letter again is just blending that picture in the cell's color.

The painter remembers what is on screen. On each frame it compares the new grid with the old one,
repaints only the columns that changed in each row, and tells the system which rectangles to update.
Typing one letter repaints a few cells, not the window.

Box drawing (`─ │ ╭ ╬`), blocks (`█ ▒ ▌`) and the prompt arrows are drawn by code instead of coming
from the font, so neighbors always touch.

No graphics card is needed: everything is painted by the CPU.

### Doing nothing, cheaply

The event loop sleeps until the operating system delivers an event. The only timers are short ones
that end an effect: the border flash of the bell and the scroll position mark.

### Startup and shutdown

- The window stays hidden until the first frame is drawn, to avoid a white flash.
- On Windows, ConPTY asks the terminal where the cursor is and waits for the answer before going on.
  `ne-vt` answers it.
- When the shell exits, the window closes.

### Safety choices

- Programs cannot read or write the clipboard by themselves (the OSC 52 sequence is ignored).
- Pasted text has control characters removed, so it cannot carry hidden commands to the terminal.
- Only `http`, `https` and `mailto` links can be opened, and only with Ctrl+click.
## 6. Change the code

Before sending a change, these three must pass:

```sh
cargo fmt --all
```

```sh
cargo clippy --workspace --all-targets -- -D warnings
```

```sh
cargo test --workspace
```

Then:

```sh
git add -A
```

```sh
git commit -m "Describe the change"
```

```sh
git push
```

Every push starts GitHub Actions (`.github/workflows/ci.yml`), which formats, lints, tests and
builds on Windows and Linux. The results are in the repository's **Actions** tab.

## 7. Measure it

```sh
cargo build --release
```

```sh
cargo run --release -p ne-bench
```

`ne-bench` prints two tables. The first opens neuralterm a few times and measures memory and CPU
while idle, memory with the history full, and the time to print a large file. The second times the
painter alone, without a window. Leave the windows alone while it runs.
Options: `--seconds 30`, `--settle 10`.

"Working set" counts all memory the process has in RAM, including parts shared with other programs.
The Task Manager "Memory" column shows only the private part, so its number is lower.
The shell runs as a separate process and is not counted.
## 8. If something goes wrong

| Problem | What to check |
|---|---|
| `linker 'link.exe' not found` | Install the Visual Studio Build Tools (step 2) |
| `cargo` is not recognized | Close and reopen the terminal after installing Rust |
| The window never appears | Run without `--release` (`cargo run -p neuralterm`) to see the error message |
| `no monospaced system font found` | Install one of the fonts listed in "Fonts" |
| A character shows as a box | No installed font that neuralterm looks at has it |
| Copy does nothing | Select the text first, then press Ctrl+Shift+C |
