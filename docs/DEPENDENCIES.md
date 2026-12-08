# Dependencies and tools

[Português](DEPENDENCIES.pt-BR.md) · [Back to the README](../README.md)

## How a dependency reaches your computer

1. Each library ("crate") is listed with an exact version in the root `Cargo.toml`.
2. `Cargo.lock` also records the exact version and checksum of every indirect crate.
3. On the first build, Cargo downloads the source from [crates.io](https://crates.io) into a cache
   in your user folder.
4. Everything is compiled on your machine and **linked into one executable**. You do not install
   these libraries separately, and they leave no services running.

The `neuralterm` program is built from about 110 crates, counting indirect ones and its own.

## Direct dependencies

| Crate | Version | License | Used by | Role |
|---|---|---|---|---|
| [alacritty_terminal](https://github.com/alacritty/alacritty) | 0.26.0 | Apache-2.0 | ne-pty, ne-vt | Pseudoterminal, escape sequence parser, grid |
| [winit](https://github.com/rust-windowing/winit) | 0.30.13 | Apache-2.0 | neuralterm | Window, keyboard, event loop |
| [wgpu](https://github.com/gfx-rs/wgpu) | 30.0.2 | MIT or Apache-2.0 | ne-render | GPU access (DirectX 12 / Vulkan) |
| [swash](https://github.com/dfrg/swash) | 0.2.10 | Apache-2.0 or MIT | ne-render | Turns font outlines into pictures |
| [crossbeam-channel](https://github.com/crossbeam-rs/crossbeam) | 0.5.17 | MIT or Apache-2.0 | ne-vt | Passes events between threads |
| [pollster](https://github.com/zesterer/pollster) | 1.0.3 | MIT or Apache-2.0 | ne-render | Waits for two GPU setup calls |
| [bytemuck](https://github.com/Lokathor/bytemuck) | 1.25.2 | Zlib, Apache-2.0 or MIT | ne-render | Safe conversion of data into GPU bytes |
| [sysinfo](https://github.com/GuillaumeGomez/sysinfo) | 0.40.5 | MIT | ne-bench only | Reads memory and CPU of a process |

## How each one behaves

**alacritty_terminal**
- Starts a "PTY reader" thread that waits for shell output and parses it.
- On Windows it adds one thread to read and one to write the ConPTY pipes, and asks Windows to notify
  it when the shell exits.
- Holds the screen and up to 10,000 lines of history in memory.
- On Windows it uses `conpty.dll` if one is found on the DLL search path, and otherwise the
  pseudoconsole built into Windows. Keep untrusted folders out of your `PATH`.

**winit**
- Runs on the main thread. With `ControlFlow::Wait` it sleeps between events.

**wgpu**
- Only one graphics backend is compiled per system, to avoid carrying unused code.
- At run time it loads Direct3D from Windows and the graphics card's driver, which live inside the
  neuralterm process and count toward its memory.
- Asks for the low power graphics adapter when there is more than one.

**swash**
- Runs on the CPU, once per new character. The result is cached in the glyph atlas.

**crossbeam-channel, pollster, bytemuck**
- Small helpers with no background activity. `pollster` is only used while the window opens.

**sysinfo**
- Not part of the terminal. Only the measuring tool includes it.

## What the executable takes from the system

On Windows, `neuralterm.exe` relies on:

| From | What for |
|---|---|
| Core Windows DLLs (`kernel32`, `user32`, `gdi32`, `dwmapi`...) | Process, window, input |
| `dxgi`, `d3d12`, `d3dcompiler_47` and the graphics driver | Drawing |
| `VCRUNTIME140.dll` and the C runtime | Required by programs built with Microsoft's compiler. If it is missing, install the Visual C++ Redistributable |
| `conhost.exe` (started by Windows) | Runs the pseudoconsole |
| A font from the Windows `Fonts` folder | Text |
| Your shell | Runs your commands |

neuralterm itself opens no network connection and installs no service.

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

No program files are published automatically: GitHub Actions only checks that the code works.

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
