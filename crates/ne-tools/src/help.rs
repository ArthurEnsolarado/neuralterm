//! `nhelp`: what can be typed and which keys do what.

const NAME: &str = "\x1b[1;38;2;126;224;160m";
const TITLE: &str = "\x1b[1;38;2;91;157;255m";
const END: &str = "\x1b[0m";

/// (what to type, English, Portuguese)
const COMMANDS: [(&str, &str, &str); 9] = [
    ("nhelp", "this list", "esta lista"),
    ("nfetch", "summary of your machine", "resumo da sua máquina"),
    ("neuralterm", "another window", "outra janela"),
    (
        "donut",
        "the spinning donut, full screen",
        "a rosquinha girando, tela cheia",
    ),
    (
        "ne-render",
        "colors, styles and symbols",
        "cores, estilos e símbolos",
    ),
    ("ne-vt", "what the terminal can do", "o que o terminal faz"),
    (
        "ne-pty",
        "the link with your shell",
        "a ligação com a sua shell",
    ),
    (
        "ne-bench",
        "measures speed and memory (minutes)",
        "mede velocidade e memória (minutos)",
    ),
    (
        "dir, cd, git...",
        "everything your shell knows",
        "tudo que a sua shell conhece",
    ),
];

/// (keys, English, Portuguese)
const KEYS: [(&str, &str, &str); 8] = [
    (
        "Ctrl+C",
        "copy the selection, or interrupt",
        "copiar a seleção, ou interromper",
    ),
    ("Ctrl+V", "paste", "colar"),
    ("Right click", "copy or paste", "copiar ou colar"),
    (
        "Ctrl+wheel",
        "bigger or smaller text",
        "aumentar ou diminuir a letra",
    ),
    (
        "Ctrl+Shift+D",
        "show or hide the corner donut",
        "mostrar ou esconder a rosquinha do canto",
    ),
    ("Ctrl+Shift+N", "new window", "janela nova"),
    (
        "Shift+PageUp",
        "go back in the history",
        "voltar no histórico",
    ),
    ("Tab", "menu of completions", "menu pra completar"),
];

pub fn text(portuguese: bool) -> String {
    let (commands, keys) = if portuguese {
        ("Comandos", "Atalhos")
    } else {
        ("Commands", "Keys")
    };
    let mut out = String::new();
    for (title, rows) in [(commands, &COMMANDS[..]), (keys, &KEYS[..])] {
        out.push_str(&format!("\n {TITLE}{title}{END}\n"));
        for &(name, english, other) in rows {
            let name = match name {
                "Right click" if portuguese => "Botão direito",
                "Ctrl+wheel" if portuguese => "Ctrl+rolagem",
                name => name,
            };
            let what = if portuguese { other } else { english };
            out.push_str(&format!("   {NAME}{name:<16}{END}{what}\n"));
        }
    }
    out.push('\n');
    out
}
