# neuralterm tutorial

[Português](TUTORIAL.pt-BR.md) · [Back to the README](../README.md)

## 1. A terminal is not a shell

Two different programs are involved:

- The **shell** (PowerShell, `cmd`, bash...) reads commands and runs them.
- The **terminal** is the window. It sends your keys to the shell and draws what the shell answers.

neuralterm is only the terminal. Your commands, and which ones exist, come from the shell. Type `cmd`
or `powershell` inside it to switch.

**Only want to use it?** The [install command](../README.md#install) is all you need. The next steps are
for building it from the source code.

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
cargo build --release
```

The first build downloads and compiles every dependency, so it takes several minutes.
Later builds only compile what changed.

This makes four programs in `target/release`: `neuralterm` (the terminal), `nfetch`, `ne-bench` and
`ne-tools`, which holds the other commands (`ne-tools help`, `ne-tools donut`...). On Windows:

```powershell
.\target\release\neuralterm.exe
```

### Add it to the Windows Start menu

This copies the programs to your user folder, one file per command, and creates a shortcut. Run it
from the project folder, with neuralterm closed.

```powershell
powershell -ExecutionPolicy Bypass -File packaging\package.ps1
$d = "$env:LOCALAPPDATA\Programs\neuralterm"
New-Item -ItemType Directory -Force $d | Out-Null
Copy-Item dist\files\* $d -Force
$s = (New-Object -ComObject WScript.Shell).CreateShortcut("$env:APPDATA\Microsoft\Windows\Start Menu\Programs\neuralterm.lnk")
$s.TargetPath = "$d\neuralterm.exe"
$s.WorkingDirectory = $env:USERPROFILE
$s.Save()
```

Then search for "neuralterm" in the Start menu. Right-click it to pin it to the taskbar.

## 4. Use it

Type commands as in any terminal. Closing the window ends the shell, and `exit` closes the window.

The window has no title bar of its own. The three buttons at the top right minimize, maximize and close it.

| To | Do this |
|---|---|
| Move the window | Drag the empty strip at the top, or Alt+drag anywhere |
| Maximize / restore | Double-click the top strip, the square button, or Ctrl+Shift+Enter |
| Resize | Drag any edge or corner |
| Minimize / close | Ctrl+Shift+M / Ctrl+Shift+W |
| New window | Ctrl+Shift+N |
| Copy | Select, then Ctrl+C, Ctrl+Shift+C or right-click |
| Paste | Ctrl+V, Ctrl+Shift+V, Shift+Insert or right-click |
| Bigger / smaller text | Ctrl+mouse wheel, or Ctrl+= and Ctrl+- (Ctrl+0 resets) |
| Show / hide the donut | Ctrl+Shift+D |
| Scroll history | Mouse wheel, Shift+PageUp/PageDown/Home/End |
| Select text / a word / a line | Drag / double click / triple click |
| Open a link | Ctrl+click |

Ctrl+C copies only while something is selected; with no selection it interrupts the running program,
as usual. Because Ctrl+V pastes, programs do not receive that key. Typing jumps back to the bottom of
the history.

To copy more than fits on screen, start selecting and drag above the top (or below the bottom) of the
text: it scrolls while you hold the button, faster the further you go.

When a program asks for the mouse (an editor or a file manager, for example), clicks go to it.
Hold Shift to select text instead.

![History and selection](screenshots/history.png)

### What happens when it opens

neuralterm starts your shell and, in it, runs `nfetch`. In PowerShell it also makes Tab open a menu of
completions (your profile is loaded as usual). If it is opened from a Windows system folder, as some
shortcuts do, it starts in your home folder instead. The folder holding `neuralterm` is added to the
end of the shell's `PATH`, so `nfetch` and the other commands can be typed anywhere. Type `nhelp` to
see them, or read [what each one does](../README.md#commands).

![Tab completion](screenshots/typing.png)

| Start with | Effect |
|---|---|
| `--no-fetch` | Do not run `nfetch` |
| `--no-donut` | Start without the donut |
| `--donut-always` | Keep the donut turning when the window is not focused |
| `-e <program> [args...]` | Run a program instead of your shell. Must come last |

### nfetch

![nfetch with made-up values](screenshots/fetch.png)

It shows the system, machine, uptime, shell, screen, processor, graphics, memory, disk, battery and
more, next to the logo. What it shows is read from your own computer and goes nowhere, but it includes
your user and computer names: before sharing a picture, use `--sample`.

| Option | Effect |
|---|---|
| `--no-logo` | Only the information |
| `--json` | Output for other programs |
| `--lang en` or `--lang pt` | Language of the labels (the system's by default) |
| `--sample` | Made-up values, for pictures |

### The donut

A ring rotated in 3D and drawn with characters, in the bottom right corner, behind the text. It is a
well-known programmer's toy, first written as `donut.c` by Andy Sloane. It turns only while the window
is focused, and it is the one thing that uses the processor while you do nothing: Ctrl+Shift+D turns
it off. It hides while a full-screen program, such as an editor, is running. The `donut` command shows
one as big as the window, until you press a key.

To run a specific program instead of your shell:

```powershell
.\target\release\neuralterm.exe -e cmd.exe
```

Programs started inside neuralterm can detect it through these variables:

| Variable | Value |
|---|---|
| `TERM_PROGRAM` | `neuralterm` |
| `NEURALTERM` | `1` |
| `NEURALTERM_PID`, `NEURALTERM_FONT`, `NEURALTERM_SHELL` | Used by `nfetch` |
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
Typing one letter repaints a few cells, not the window. The whole picture is still sent again when
Windows asks for it, and at most once a second while drawing, in case the system lost it without
saying so.

Box drawing (`─ │ ╭ ╬`), blocks (`█ ▒ ▌`) and the prompt arrows are drawn by code instead of coming
from the font, so neighbors always touch.

No graphics card is needed: everything is painted by the CPU.

### Doing nothing, cheaply

The event loop sleeps until the operating system delivers an event. Timers exist only while something
is moving: the bell's border flash, the scroll position mark, a selection dragged past the edge, and
the donut (20 frames per second). With the donut off, an idle window does no work.

### Resizing

The shell is told the new size once the window stops changing. On Windows, ConPTY then draws its whole
screen again, and it never brings old lines back from the history. neuralterm does the same: the line
at the top stays at the top, and a bigger window gets its free space at the bottom. Scroll up to see
what came before. Without this, the redraw would land on top of old lines and erase them.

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

To publish a new version, change `version` in the root `Cargo.toml`, run `cargo build`, commit both
`Cargo.toml` and `Cargo.lock`, push, and then push a tag with that number:

```sh
git tag v0.0.2
```

```sh
git push origin v0.0.2
```

The tag starts `.github/workflows/release.yml`, which tests, builds the zip with
`packaging/package.ps1` and publishes it. The install command always takes the latest one.

## 7. Measure it

```sh
cargo build --release
```

```sh
cargo run --release -p ne-bench
```

`ne-bench` prints two tables. The first opens neuralterm a few times and measures memory and CPU
while idle (with and without the donut), memory with the history full, and the time to print a large
file. The second times the painter alone, without a window. Leave the windows alone while it runs.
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
| Copy does nothing | Select the text first, then press Ctrl+C or right-click |
| The window is white, with only some parts painted | Update to 0.0.3 or newer with the install command |
| `nfetch` is not recognized | Build everything with `cargo build --release`, not only the terminal |
| `nhelp`, `donut` or `ne-vt` is not recognized | Run the install command again, with neuralterm closed. From source, use the files made by `packaging/package.ps1` |
