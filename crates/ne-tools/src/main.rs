//! The small commands of neuralterm, all in one program.
//!
//! The download carries a copy of it under each command's name. From a build of the
//! source code, give the name as the first argument: `ne-tools donut`.

mod console;
mod donut;
mod help;
mod show;

use std::process::ExitCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tool {
    Help,
    Donut,
    Render,
    Vt,
    Pty,
}

impl Tool {
    fn named(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "nhelp" | "help" => Some(Self::Help),
            "donut" | "ne-donut" => Some(Self::Donut),
            "render" | "ne-render" => Some(Self::Render),
            "vt" | "ne-vt" => Some(Self::Vt),
            "pty" | "ne-pty" => Some(Self::Pty),
            _ => None,
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // The name of the file says which command this is.
    let by_name = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.file_stem()?.to_str().and_then(Tool::named));
    let tool = by_name
        .or_else(|| args.first().and_then(|name| Tool::named(name)))
        .unwrap_or(Tool::Help);

    let portuguese = match args.iter().position(|arg| arg == "--lang") {
        Some(at) => args.get(at + 1).is_some_and(|code| code.starts_with("pt")),
        None => console::portuguese(),
    };
    console::enable_colors();

    let done = match tool {
        Tool::Help => console::print(&help::text(portuguese)),
        Tool::Donut => donut::spin(portuguese),
        Tool::Render => console::print(&show::render(portuguese)),
        Tool::Vt => console::print(&show::vt(portuguese)),
        Tool::Pty => console::print(&show::pty(portuguese)),
    };
    // A closed pipe is not worth an error message.
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_name_is_known() {
        for name in ["nhelp", "donut", "ne-donut", "ne-render", "ne-vt", "NE-PTY"] {
            assert!(Tool::named(name).is_some(), "{name}");
        }
        assert_eq!(Tool::named("ne-tools"), None);
    }

    #[test]
    fn help_lists_every_command() {
        for portuguese in [false, true] {
            let help = help::text(portuguese);
            for name in [
                "nhelp",
                "nfetch",
                "neuralterm",
                "donut",
                "ne-render",
                "ne-vt",
                "ne-pty",
                "ne-bench",
            ] {
                assert!(help.contains(name), "{name}");
            }
        }
    }
}
