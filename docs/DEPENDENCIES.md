# Dependencies and tools

[Português](DEPENDENCIES.pt-BR.md) · [Back to the README](../README.md)

## How a dependency reaches your computer

1. Each library ("crate") is listed with an exact version in the root `Cargo.toml`.
2. `Cargo.lock` also records the exact version and checksum of every indirect crate.
3. On the first build, Cargo downloads the source from [crates.io](https://crates.io) into a cache
   in your user folder.
4. Everything is compiled on your machine and **linked into one executable**. You do not install
   these libraries separately, and they leave no services running.

On Windows, the `neuralterm` program is built from about 70 crates and `nfetch` from about 20, counting
indirect ones and the project's own. The donut uses no outside library.

## Direct dependencies

| Crate | Version | License | Used by | Role |
|---|---|---|---|---|
| [alacritty_terminal](https://github.com/alacritty/alacritty) | 0.26.0 | Apache-2.0 | ne-pty, ne-vt | Pseudoterminal, escape sequence parser, grid |
| [winit](https://github.com/rust-windowing/winit) | 0.30.13 | Apache-2.0 | neuralterm | Window, keyboard, mouse, event loop |
| [softbuffer](https://github.com/rust-windowing/softbuffer) | 0.4.8 | MIT or Apache-2.0 | neuralterm | Puts a block of pixels in the window |
| [swash](https://github.com/dfrg/swash) | 0.2.10 | Apache-2.0 or MIT | ne-render | Turns font outlines into pictures |
| [memmap2](https://github.com/RazrFalcon/memmap2-rs) | 0.9.12 | MIT or Apache-2.0 | ne-render | Maps font files into memory |
| [arboard](https://github.com/1Password/arboard) | 3.7.0 | MIT or Apache-2.0 | neuralterm | Clipboard |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.61.2 | MIT or Apache-2.0 | neuralterm, ne-fetch, ne-tools (Windows) | Transparency, icon, opening links; system details; console |
| [crossbeam-channel](https://github.com/crossbeam-rs/crossbeam) | 0.5.17 | MIT or Apache-2.0 | ne-vt | Passes events between threads |
| [sysinfo](https://github.com/GuillaumeGomez/sysinfo) | 0.40.5 | MIT | ne-fetch, ne-bench | Reads system and process information |

## How each one behaves

**alacritty_terminal**
- Starts a "PTY reader" thread that waits for shell output and parses it.
- On Windows it adds one thread to read and one to write the ConPTY pipes, and asks Windows to notify
  it when the shell exits.
- Holds the screen and up to 10,000 lines of history in memory, so memory grows as the history fills.
- On Windows it uses `conpty.dll` if one is found on the DLL search path, and otherwise the
  pseudoconsole built into Windows. Keep untrusted folders out of your `PATH`.
- Its clipboard sequence (OSC 52) is switched off.

**winit**
- Runs on the main thread and sleeps between events.

**softbuffer**
- Gives the painter a block of memory the size of the window. On Windows the changed rectangles are
  copied to the screen with GDI; on Linux through X11 or Wayland. No graphics driver is loaded by
  neuralterm to draw.

**swash**
- Runs on the CPU, once per new character and style. The result is cached.

**memmap2**
- Lets the system read only the parts of a font file that are used. Fallback fonts are opened the
  first time a character needs them.

**arboard**
- Touched only when you copy or paste. On Linux with X11, copied text stays available while the
  window that copied it is open.

**windows-sys**
- Plain declarations of Windows functions, with no code running on its own.

**crossbeam-channel**
- A small helper with no background activity.

**sysinfo**
- Not part of the terminal itself. `nfetch` and the measuring tool include it, and it works only while
  they run.

## What the executable takes from the system

Nothing has to be installed besides Windows: Microsoft's C runtime is built into the executables
(`.cargo/config.toml`). On Windows, `neuralterm.exe` relies on:

| From | What for |
|---|---|
| Core Windows DLLs (`kernel32`, `user32`, `gdi32`, `dwmapi`, `shell32`...) | Process, window, input, drawing |
| `conhost.exe` (started by Windows) | Runs the pseudoconsole |
| Fonts from the Windows and user font folders | Text |
| Registry, read only (`nfetch`) | Graphics adapter and machine model |
| Your shell | Runs your commands |

neuralterm itself opens no network connection and installs no service. Ctrl+click on a link hands the
address to your default browser or mail program.
## The icon

The `$>` icon is `crates/neuralterm/assets/neuralterm.ico`. A short build script
(`crates/neuralterm/build.rs`) puts it inside the Windows executable, with no extra tool or library.

## Tools

| Tool | What it does here |
|---|---|
| `rustup` | Installs and updates Rust |
| `cargo` | Downloads dependencies, builds, tests |
| `rustfmt` | Keeps the code formatted the same way |
| `clippy` | Points out likely mistakes |
| Visual Studio Build Tools (Windows) | Linker and Windows libraries |
| Git | Version history; `git push` sends it to GitHub |
| GitHub Actions | Repeats format, lint, tests and build on Windows and Linux after each push |

Programs are published only when a version tag is pushed: GitHub builds them on its own machines and
attaches the zip and its SHA-256 to a release. The zip carries the licenses of every library inside it
(`LICENSES.txt`).

## Release build settings

`lto = "fat"`, `codegen-units = 1`, `panic = "abort"` and `strip = true` trade longer build time for
a smaller executable.

## Updating a dependency

1. Change the version in the root `Cargo.toml`.
2. Run `cargo build` and read the crate's changelog if something breaks.
3. Run the format, lint and test commands from the [tutorial](TUTORIAL.md#6-change-the-code).
4. Commit `Cargo.toml` together with `Cargo.lock`.

To see the whole tree:

```sh
cargo tree -p neuralterm
```
