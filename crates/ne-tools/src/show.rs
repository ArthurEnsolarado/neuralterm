//! `ne-render`, `ne-vt` and `ne-pty`: each shows its part of the terminal at work.

use crate::console;

const END: &str = "\x1b[0m";
const TITLE: &str = "\x1b[1;38;2;91;157;255m";
const GRAY: &str = "\x1b[38;2;118;131;163m";
const HOME: &str = "https://github.com/ArthurEnsolarado/neuralterm";

fn styled(code: &str, text: &str) -> String {
    format!("\x1b[{code}m{text}{END}")
}

fn heading(name: &str, what: &str) -> String {
    format!("\n {TITLE}{name}{END}  {GRAY}{what}{END}\n\n")
}

fn variable(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| "-".to_owned())
}

fn rows(list: &[(&str, String)]) -> String {
    let mut out = String::new();
    for (name, value) in list {
        out.push_str(&format!("   {name:<26}{value}\n"));
    }
    out
}

/// How text is drawn: colors, styles, lines and symbols.
pub fn render(portuguese: bool) -> String {
    let what = if portuguese {
        "como o texto é desenhado"
    } else {
        "how text is drawn"
    };
    let mut out = heading("ne-render", what);
    for first in [40, 100] {
        out.push_str("   ");
        for color in first..first + 8 {
            out.push_str(&styled(&color.to_string(), "    "));
        }
        out.push('\n');
    }
    out.push_str("   ");
    for step in 0..64 {
        out.push_str(&format!("\x1b[48;2;{};{};255m ", step * 4, 157 - step));
    }
    out.push_str(END);
    out.push_str("\n\n   ");
    for (code, name) in [
        ("1", "bold"),
        ("3", "italic"),
        ("1;3", "bold italic"),
        ("4", "underline"),
        ("9", "strikeout"),
        ("7", " inverse "),
        ("2", "dim"),
    ] {
        out.push_str(&styled(code, name));
        out.push_str("  ");
    }
    out.push_str("\n\n   ╭──────────┬──────────╮   ╔════════╗\n");
    out.push_str("   │ name     │ value    │   ║ double ║\n");
    out.push_str("   ╰──────────┴──────────╯   ╚════════╝\n");
    out.push_str("   ▁▂▃▄▅▆▇█  ░▒▓  ✓ ✗ → λ  日本語  ação\n\n");
    out
}

/// What the engine understands.
pub fn vt(portuguese: bool) -> String {
    let (what, size, colors, history, links, click, full, mouse, yes) = if portuguese {
        (
            "o motor do terminal",
            "Tamanho agora",
            "Cores",
            "Histórico",
            "Links",
            "(Ctrl+clique)",
            "Programas de tela cheia",
            "Mouse nos programas",
            "sim",
        )
    } else {
        (
            "the terminal engine",
            "Size now",
            "Colors",
            "History",
            "Links",
            "(Ctrl+click)",
            "Full-screen programs",
            "Mouse in programs",
            "yes",
        )
    };
    let now =
        console::size().map_or_else(|| "-".to_owned(), |(cols, rows)| format!("{cols} x {rows}"));
    let ours = std::env::var_os("NEURALTERM").is_some();
    let lines = if ours {
        if portuguese {
            "10.000 linhas"
        } else {
            "10,000 lines"
        }
    } else {
        "-"
    };
    heading("ne-vt", what)
        + &rows(&[
            (size, now),
            (colors, "16, 256, 24 bit".to_owned()),
            (history, lines.to_owned()),
            (full, yes.to_owned()),
            (mouse, yes.to_owned()),
            (
                links,
                format!("\x1b]8;;{HOME}\x1b\\neuralterm\x1b]8;;\x1b\\ {GRAY}{click}{END}"),
            ),
        ])
        + "\n"
}

/// The pseudoterminal: what joins the window to the shell.
pub fn pty(portuguese: bool) -> String {
    let (what, kind, shell, window, own, font, outside) = if portuguese {
        (
            "a ligação entre a janela e a shell",
            "Tipo",
            "Shell",
            "Processo da janela",
            "Este comando",
            "Fonte",
            "Esta janela não é o neuralterm.",
        )
    } else {
        (
            "what joins the window to the shell",
            "Kind",
            "Shell",
            "Window process",
            "This command",
            "Font",
            "This window is not neuralterm.",
        )
    };
    let backend = if cfg!(windows) { "ConPTY" } else { "openpty" };
    let mut out = heading("ne-pty", what)
        + &rows(&[
            (kind, backend.to_owned()),
            (shell, variable("NEURALTERM_SHELL")),
            (window, variable("NEURALTERM_PID")),
            (own, std::process::id().to_string()),
            (font, variable("NEURALTERM_FONT")),
        ]);
    if std::env::var_os("NEURALTERM").is_none() {
        out.push_str(&format!("\n   {GRAY}{outside}{END}\n"));
    }
    out + "\n"
}
