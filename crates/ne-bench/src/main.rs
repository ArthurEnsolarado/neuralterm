//! Measures neuralterm and prints tables.
//!
//! `ne-bench [--seconds 60] [--settle 5]`, after `cargo build --release`.

mod paint;
mod process;

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

fn option(args: &[String], name: &str, default: u64) -> u64 {
    args.iter()
        .position(|arg| arg == name)
        .and_then(|index| args.get(index + 1))
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let settle = Duration::from_secs(option(&args, "--settle", 5));
    let window = Duration::from_secs(option(&args, "--seconds", 60).max(1));

    let exe: PathBuf = std::env::current_exe()?
        .with_file_name(format!("neuralterm{}", std::env::consts::EXE_SUFFIX));
    let binary_size = std::fs::metadata(&exe)
        .map_err(|error| format!("build neuralterm first ({error})"))?
        .len();

    let minutes = (2 * window + 3 * settle).as_secs().div_ceil(60);
    eprintln!("Measuring for about {minutes} min. Leave the windows that open alone.");
    eprintln!("Medindo por uns {minutes} min. Não mexa nas janelas que abrirem.\n");
    process::report(&exe, binary_size, settle, window)?;
    println!();
    paint::report()?;
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ne-bench: {error}");
            ExitCode::FAILURE
        }
    }
}
