//! Command line options and how the shell is started.

use std::path::{Path, PathBuf};

use ne_vt::Command;

use crate::terminal::DonutOptions;

#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    pub command: Command,
    pub donut: DonutOptions,
}

/// `neuralterm [--no-fetch] [--no-donut] [--donut-always] [-e <program> [args...]]`
pub fn options(args: impl Iterator<Item = String>) -> Options {
    let mut args = args;
    let mut fetch = true;
    let mut donut = DonutOptions {
        enabled: true,
        always: false,
    };
    let mut command = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--no-fetch" => fetch = false,
            "--no-donut" => donut.enabled = false,
            "--donut-always" => donut.always = true,
            // Everything after the program belongs to it.
            "-e" => {
                command = args.next().map(|program| Command {
                    program,
                    args: args.by_ref().collect(),
                    ..Command::default()
                });
            }
            _ => {}
        }
    }
    Options {
        command: command
            .unwrap_or_else(|| shell(ne_vt::default_shell(), fetch && fetch_is_there())),
        donut,
    }
}

/// `nfetch` is its own program: asking for it when it was not built would print an error.
fn fetch_is_there() -> bool {
    let name = format!("nfetch{}", std::env::consts::EXE_SUFFIX);
    std::env::current_exe().is_ok_and(|exe| exe.with_file_name(name).is_file())
}

/// Adds what neuralterm does when it opens the user's own shell.
fn shell(mut command: Command, fetch: bool) -> Command {
    let name = Path::new(&command.program)
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    command
        .env
        .push(("NEURALTERM_SHELL".to_owned(), name.clone()));

    let args: &[&str] = match name.as_str() {
        // Tab shows every choice in a menu. The user's profile still loads first.
        "pwsh" | "powershell" => {
            let tab = "Set-PSReadLineKeyHandler -Key Tab -Function MenuComplete";
            let script = if fetch {
                format!("{tab}; nfetch")
            } else {
                tab.to_owned()
            };
            command.args = ["-NoLogo", "-NoExit", "-Command", &script]
                .map(str::to_owned)
                .to_vec();
            return command;
        }
        "cmd" if fetch => &["/k", "nfetch"],
        _ => &[],
    };
    command.args = args.iter().map(|arg| (*arg).to_owned()).collect();

    // Other shells: print first, then become the shell.
    if cfg!(not(windows)) && fetch {
        let program = std::mem::replace(&mut command.program, "/bin/sh".to_owned());
        command.args = ["-c", "nfetch; exec \"$0\"", &program]
            .map(str::to_owned)
            .to_vec();
    }
    command
}

/// Puts the folder with `neuralterm` and `nfetch` at the end of the shell's `PATH`.
pub fn add_to_path(command: &mut Command) {
    let Some(folder) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
    else {
        return;
    };
    let current = std::env::var_os("PATH").unwrap_or_default();
    // At the end, so it never takes the place of another program.
    let paths = std::env::split_paths(&current).chain([folder]);
    if let Some(joined) = std::env::join_paths(paths)
        .ok()
        .and_then(|joined| joined.into_string().ok())
    {
        command.env.push(("PATH".to_owned(), joined));
    }
}

/// Shortcuts often start programs inside the system folder; begin in the home folder instead.
pub fn leave_system_folder() {
    if !cfg!(windows) {
        return;
    }
    let (Ok(current), Some(system), Some(home)) = (
        std::env::current_dir(),
        std::env::var_os("WINDIR"),
        std::env::var_os("USERPROFILE"),
    ) else {
        return;
    };
    let installed = std::env::current_exe()
        .ok()
        .is_some_and(|exe| exe.parent() == Some(current.as_path()));
    if installed || is_inside(&current, &PathBuf::from(system)) {
        // Staying where we are is the only fallback there is.
        let _ = std::env::set_current_dir(home);
    }
}

/// Windows paths ignore case.
fn is_inside(path: &Path, folder: &Path) -> bool {
    let lower = |path: &Path| PathBuf::from(path.to_string_lossy().to_lowercase());
    lower(path).starts_with(lower(folder))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Options {
        options(args.iter().map(|arg| (*arg).to_owned()))
    }

    fn named(program: &str) -> Command {
        Command {
            program: program.to_owned(),
            ..Command::default()
        }
    }

    #[test]
    fn dash_e_picks_the_program_and_keeps_its_arguments() {
        let options = parse(&["--no-donut", "-e", "cmd.exe", "/k", "--no-fetch"]);
        assert_eq!(options.command.program, "cmd.exe");
        assert_eq!(options.command.args, ["/k", "--no-fetch"]);
        assert!(options.command.env.is_empty());
        assert!(!options.donut.enabled);
    }

    #[test]
    fn the_donut_is_on_by_default() {
        let options = parse(&[]);
        assert!(options.donut.enabled && !options.donut.always);
    }

    #[test]
    fn powershell_shows_the_fetch_unless_told_not_to() {
        let with = shell(named("powershell.exe"), true);
        assert!(with.args.last().unwrap().ends_with("; nfetch"));
        let without = shell(named("pwsh.exe"), false);
        assert!(!without.args.last().unwrap().contains("nfetch"));
        assert_eq!(without.env[0].1, "pwsh");
    }

    #[test]
    fn folders_are_compared_without_case() {
        let windows = Path::new("c:/windows");
        assert!(is_inside(Path::new("C:/WINDOWS/System32"), windows));
        assert!(!is_inside(Path::new("C:/Users"), windows));
    }
}
