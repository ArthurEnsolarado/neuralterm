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
You also need a Vulkan driver and a monospaced font (DejaVu Sans Mono or Liberation Mono).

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

![Unicode and box drawing](screenshots/unicode.png)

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
    UI --> R[ne-render: glyph atlas and GPU]
    R --> W[Window]
```

1. The window receives a key press. `neuralterm/src/keys.rs` turns it into bytes: Enter becomes
   `\r`, Ctrl+C becomes byte 3, the up arrow becomes `ESC [ A`.
2. The bytes go into the **pseudoterminal**: ConPTY on Windows, `openpty` on Linux. To the shell it
   looks like a real terminal.
3. The terminal does not draw what you typed. The shell sends it back (the "echo").
4. A separate **IO thread** reads the shell's output and feeds it to the parser, which understands
   escape sequences and updates a grid of cells.
5. The IO thread wakes the window. A flood of output queues only one redraw at a time.
6. The window thread copies the visible grid and the renderer draws it.

### Drawing text

The GPU cannot draw letters by itself. The first time a character appears, `swash` turns its font
outline into a small grayscale picture. The picture is stored in one 1024 x 1024 texture, the
**glyph atlas**. After that, drawing the letter is just copying a rectangle from the atlas.

The font is the first one found: Cascadia Mono, Consolas or Courier New on Windows; DejaVu Sans
Mono or Liberation Mono on Linux.

### Doing nothing, cheaply

The event loop uses `ControlFlow::Wait`: the process sleeps until the operating system delivers an
event. There are no timers redrawing the window and no polling loops of its own.

### Startup and shutdown

- The window stays hidden until the first frame is drawn, to avoid a white flash.
- On Windows, ConPTY asks the terminal where the cursor is and waits for the answer before going on.
  `ne-vt` answers it.
- When the shell exits, the window closes.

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

`ne-bench` opens neuralterm, waits 5 seconds, measures for 60 seconds, closes it and prints a table.
Leave the window alone while it runs. Options: `--seconds 30`, `--settle 10`.

"Working set" counts all memory the process has in RAM, including parts shared with other programs.
The Task Manager "Memory" column shows only the private part, so its number is lower.
The shell runs as a separate process and is not counted.

## 8. If something goes wrong

| Problem | What to check |
|---|---|
| `linker 'link.exe' not found` | Install the Visual Studio Build Tools (step 2) |
| `cargo` is not recognized | Close and reopen the terminal after installing Rust |
| The window never appears | Run without `--release` (`cargo run -p neuralterm`) to see the error message; update the graphics driver |
| `no monospaced system font found` | Install one of the fonts listed in "Drawing text" |
| A character shows as a box | The font does not have it |
