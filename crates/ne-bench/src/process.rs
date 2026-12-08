//! Memory, CPU and output speed of the real program.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::thread::sleep;
use std::time::{Duration, Instant};

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

const MIB: f64 = 1024.0 * 1024.0;
/// More than the 10,000 lines of history, so it is completely full.
const HISTORY_LINES: usize = 12_000;
const FLOOD_LINES: usize = 100_000;

struct Sample {
    working_set: u64,
    private: u64,
    cpu_ms: u64,
}

fn sample(system: &mut System, child: &Child) -> Result<Sample, &'static str> {
    let pid = Pid::from_u32(child.id());
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing().with_memory().with_cpu(),
    );
    let process = system
        .process(pid)
        .ok_or("neuralterm closed during the measurement")?;
    Ok(Sample {
        working_set: process.memory(),
        private: process.virtual_memory(),
        cpu_ms: process.accumulated_cpu_time(),
    })
}

fn stop(mut child: Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// A temporary file of colored lines, 100 columns wide.
fn text_file(name: &str, lines: usize) -> std::io::Result<PathBuf> {
    let path = std::env::temp_dir().join(name);
    let mut out = BufWriter::new(File::create(&path)?);
    let filler = "abcdefghij".repeat(8);
    for line in 0..lines {
        let color = 31 + line % 6;
        writeln!(out, "{line:>8} \x1b[{color}m{filler}\x1b[0m done\r")?;
    }
    out.flush()?;
    Ok(path)
}

/// Arguments that make neuralterm print a file, and then optionally wait.
fn print_file(file: &Path, stay: bool) -> Vec<String> {
    let file = file.display();
    let (shell, flag, script) = if cfg!(windows) {
        let wait = if stay {
            " & ping -n 600 127.0.0.1 >nul"
        } else {
            ""
        };
        ("cmd.exe", "/c", format!("type {file}{wait}"))
    } else {
        let wait = if stay { "; sleep 600" } else { "" };
        ("sh", "-c", format!("cat {file}{wait}"))
    };
    ["--no-donut", "-e", shell, flag, &script]
        .map(str::to_owned)
        .to_vec()
}

/// Memory after settling, and the share of one CPU core used over `window`.
fn idle(
    system: &mut System,
    exe: &Path,
    flag: &str,
    settle: Duration,
    window: Duration,
) -> Result<(Sample, f64), Box<dyn std::error::Error>> {
    let child = Command::new(exe).arg(flag).spawn()?;
    sleep(settle);
    let measured = sample(system, &child).and_then(|start| {
        let clock = Instant::now();
        sleep(window);
        sample(system, &child).map(|end| (start, end, clock.elapsed()))
    });
    stop(child);
    let (start, end, elapsed) = measured?;
    let cpu = (end.cpu_ms - start.cpu_ms) as f64 / elapsed.as_millis() as f64 * 100.0;
    Ok((end, cpu))
}

pub fn report(
    exe: &Path,
    binary_size: u64,
    settle: Duration,
    window: Duration,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut system = System::new()?;

    // Idle, with the default shell; then with the donut turning all the time.
    let (still, cpu) = idle(&mut system, exe, "--no-donut", settle, window)?;
    let (spinning, donut_cpu) = idle(&mut system, exe, "--donut-always", settle, window)?;

    // The same with the history full.
    let history = text_file("neuralterm-bench-history.txt", HISTORY_LINES)?;
    let child = Command::new(exe).args(print_file(&history, true)).spawn()?;
    sleep(settle);
    let full = sample(&mut system, &child);
    stop(child);
    let full = full?;
    let _ = std::fs::remove_file(history);

    // Time to start, show a large output and close.
    let flood = text_file("neuralterm-bench-flood.txt", FLOOD_LINES)?;
    let flood_size = std::fs::metadata(&flood)?.len() as f64 / MIB;
    let clock = Instant::now();
    let status = Command::new(exe).args(print_file(&flood, false)).status()?;
    let flood_time = clock.elapsed();
    let _ = std::fs::remove_file(flood);
    if !status.success() {
        return Err("neuralterm failed on the large output".into());
    }

    let mb = |bytes: u64| bytes as f64 / MIB;
    println!("| Process (idle, {} s) | Value |", window.as_secs());
    println!("|---|---|");
    println!("| Memory, working set | {:.1} MB |", mb(still.working_set));
    println!("| Memory, private bytes | {:.1} MB |", mb(still.private));
    println!(
        "| Memory, working set, history full | {:.1} MB |",
        mb(full.working_set)
    );
    println!(
        "| Memory, private bytes, history full | {:.1} MB |",
        mb(full.private)
    );
    println!("| CPU, one core | {cpu:.2} % |");
    println!(
        "| Memory, working set, donut turning | {:.1} MB |",
        mb(spinning.working_set)
    );
    println!("| CPU, one core, donut turning | {donut_cpu:.2} % |");
    println!(
        "| Printing {flood_size:.1} MB, start to exit | {:.2} s |",
        flood_time.as_secs_f64()
    );
    println!("| Binary size | {:.2} MB |", mb(binary_size));
    Ok(())
}
