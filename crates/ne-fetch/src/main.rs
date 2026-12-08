//! `nfetch`: a summary of the machine next to the neuralterm logo.
//!
//! `nfetch [--no-logo] [--json] [--lang en|pt] [--sample]`

mod info;
mod platform;
mod render;

use std::io::{IsTerminal, Write};
use std::process::ExitCode;

use info::{Info, Language};

const HELP: &str = "\
nfetch [options]
  --no-logo      only the information
  --json         machine readable output
  --lang en|pt   language of the labels
  --sample       made-up values, for pictures and tests";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |name: &str| args.iter().any(|arg| arg == name);
    if has("--help") || has("-h") {
        println!("{HELP}");
        return ExitCode::SUCCESS;
    }
    let language = match args.iter().position(|arg| arg == "--lang") {
        Some(at) => Language::from_code(args.get(at + 1).map_or("", String::as_str)),
        None => platform::language(),
    };
    let info = if has("--sample") {
        Info::sample(language)
    } else {
        Info::collect(language)
    };

    let out = if has("--json") {
        render::json(&info)
    } else {
        let colors = std::io::stdout().is_terminal();
        if colors {
            platform::enable_colors();
        }
        render::text(
            &info,
            &render::Look {
                logo: !has("--no-logo"),
                colors,
                width: platform::width().unwrap_or(100),
            },
        )
    };
    // A closed pipe is not an error worth reporting.
    match std::io::stdout().write_all(out.as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
