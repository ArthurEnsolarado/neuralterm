//! Starts a program inside a pseudoterminal: ConPTY on Windows, openpty on Linux.

use std::collections::HashMap;
use std::io;

use alacritty_terminal::event::WindowSize;
use alacritty_terminal::tty::{self, Options, Shell};

pub use alacritty_terminal::tty::Pty;

/// Terminal size in cells, plus the size of one cell in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub cols: u16,
    pub rows: u16,
    pub cell_width: u16,
    pub cell_height: u16,
}

impl From<Size> for WindowSize {
    fn from(size: Size) -> Self {
        WindowSize {
            num_lines: size.rows,
            num_cols: size.cols,
            cell_width: size.cell_width,
            cell_height: size.cell_height,
        }
    }
}

/// A program, its arguments and extra environment variables.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Command {
    pub program: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
}

/// The user's shell.
///
/// On Windows: PowerShell 7, then Windows PowerShell, then `cmd`. Elsewhere: `$SHELL`.
pub fn default_shell() -> Command {
    #[cfg(windows)]
    let program = ["pwsh.exe", "powershell.exe"]
        .into_iter()
        .find(|name| in_path(name))
        .unwrap_or("cmd.exe")
        .to_owned();

    #[cfg(not(windows))]
    let program = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_owned());

    Command {
        program,
        ..Command::default()
    }
}

#[cfg(windows)]
fn in_path(name: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|path| std::env::split_paths(&path).any(|dir| dir.join(name).is_file()))
}

/// ConPTY receives one command line, so a program path with spaces must be quoted.
#[cfg(windows)]
fn quote_program(program: &str) -> String {
    if program.contains(' ') && !program.starts_with('"') {
        format!("\"{program}\"")
    } else {
        program.to_owned()
    }
}

/// Runs `command` attached to a new pseudoterminal.
pub fn spawn(command: &Command, size: Size) -> io::Result<Pty> {
    let mut env = HashMap::new();
    env.insert("TERM_PROGRAM".to_owned(), "neuralterm".to_owned());
    env.insert("NEURALTERM".to_owned(), "1".to_owned());
    env.insert("COLORTERM".to_owned(), "truecolor".to_owned());
    #[cfg(not(windows))]
    env.insert("TERM".to_owned(), "xterm-256color".to_owned());
    env.extend(command.env.iter().cloned());

    #[cfg(windows)]
    let program = quote_program(&command.program);
    #[cfg(not(windows))]
    let program = command.program.clone();

    let options = Options {
        shell: Some(Shell::new(program, command.args.clone())),
        env,
        #[cfg(windows)]
        escape_args: true,
        ..Options::default()
    };

    tty::new(&options, size.into(), 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_shell_is_not_empty() {
        assert!(!default_shell().program.is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn quotes_only_paths_with_spaces() {
        assert_eq!(quote_program("cmd.exe"), "cmd.exe");
        assert_eq!(
            quote_program(r"C:\Program Files\x.exe"),
            r#""C:\Program Files\x.exe""#
        );
    }
}
