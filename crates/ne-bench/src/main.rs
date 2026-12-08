//! Measures idle memory and CPU of a running neuralterm and prints a table.
//!
//! `ne-bench [--seconds 60] [--settle 5]`, after `cargo build --release`.

use std::process::{Command, ExitCode};
use std::thread::sleep;
use std::time::{Duration, Instant};

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

const MIB: f64 = 1024.0 * 1024.0;

struct Sample {
    working_set: u64,
    private: u64,
    cpu_ms: u64,
}

fn sample(system: &mut System, pid: Pid) -> Option<Sample> {
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing().with_memory().with_cpu(),
    );
    system.process(pid).map(|process| Sample {
        working_set: process.memory(),
        private: process.virtual_memory(),
        cpu_ms: process.accumulated_cpu_time(),
    })
}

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

    let exe = std::env::current_exe()?
        .with_file_name(format!("neuralterm{}", std::env::consts::EXE_SUFFIX));
    let binary_size = std::fs::metadata(&exe)
        .map_err(|error| format!("build neuralterm first ({error})"))?
        .len();

    let mut child = Command::new(&exe).spawn()?;
    let pid = Pid::from_u32(child.id());
    let mut system = System::new()?;

    sleep(settle);
    let measured = sample(&mut system, pid).and_then(|start| {
        let clock = Instant::now();
        sleep(window);
        sample(&mut system, pid).map(|end| (start, end, clock.elapsed()))
    });
    let _ = child.kill();
    let _ = child.wait();
    let (start, end, elapsed) = measured.ok_or("neuralterm closed during the measurement")?;

    // Share of one CPU core.
    let cpu = (end.cpu_ms - start.cpu_ms) as f64 / elapsed.as_millis() as f64 * 100.0;

    println!("| Metric (idle, {} s) | Value |", window.as_secs());
    println!("|---|---|");
    println!(
        "| Memory, working set | {:.1} MB |",
        end.working_set as f64 / MIB
    );
    println!(
        "| Memory, private bytes | {:.1} MB |",
        end.private as f64 / MIB
    );
    println!("| CPU, one core | {cpu:.2} % |");
    println!("| Binary size | {:.2} MB |", binary_size as f64 / MIB);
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
