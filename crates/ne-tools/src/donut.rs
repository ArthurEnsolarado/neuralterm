//! The donut as big as the window.

use std::io::{self, IsTerminal, Read};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use ne_donut::Donut;

use crate::console::{self, KeyByKey};

/// 20 frames per second.
const FRAME: Duration = Duration::from_millis(50);
/// Bigger than this only costs more CPU.
const MOST_ROWS: usize = 40;
const BLUE: &str = "\x1b[38;2;91;157;255m";
const GRAY: &str = "\x1b[38;2;118;131;163m";

/// Rows and columns of a round donut that fits, leaving a line for the hint.
/// Characters are about twice as tall as wide.
fn fit(cols: usize, rows: usize) -> (usize, usize) {
    let rows = rows.saturating_sub(2).min(cols / 2).min(MOST_ROWS);
    (rows * 2, rows)
}

/// Everything to send for one picture, centered in a window of `cols` by `rows`.
fn picture(donut: &Donut, cols: usize, rows: usize) -> String {
    let left = (cols - donut.cols()) / 2 + 1;
    let top = rows.saturating_sub(donut.rows() + 1) / 2 + 1;
    let mut out = String::from(BLUE);
    for (row, line) in donut.cells().chunks(donut.cols().max(1)).enumerate() {
        out.push_str(&format!("\x1b[{};{left}H", top + row));
        out.extend(line);
    }
    out
}

pub fn spin(portuguese: bool) -> io::Result<()> {
    if !io::stdout().is_terminal() || !io::stdin().is_terminal() {
        let mut donut = Donut::new(44, 22);
        donut.render(0.0);
        let lines: Vec<String> = donut
            .cells()
            .chunks(44)
            .map(|line| line.iter().collect())
            .collect();
        return console::print(&(lines.join("\n") + "\n"));
    }

    let _keys = KeyByKey::new();
    let (pressed, key) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = io::stdin().read(&mut [0u8; 16]);
        let _ = pressed.send(());
    });

    // The alternate screen: what was there comes back on leaving.
    console::print("\x1b[?1049h\x1b[?25l")?;
    let result = turn(portuguese, &key);
    console::print("\x1b[0m\x1b[?25h\x1b[?1049l")?;
    result
}

fn turn(portuguese: bool, key: &mpsc::Receiver<()>) -> io::Result<()> {
    let hint = if portuguese {
        "qualquer tecla sai"
    } else {
        "press any key to leave"
    };
    let started = Instant::now();
    let mut size = (0, 0);
    let mut donut = Donut::new(0, 0);
    loop {
        let now = console::size().unwrap_or((80, 24));
        if now != size {
            size = now;
            let (cols, rows) = fit(size.0, size.1);
            donut = Donut::new(cols, rows);
            let left = size.0.saturating_sub(hint.len()) / 2 + 1;
            console::print(&format!(
                "\x1b[0m\x1b[2J\x1b[{};{left}H{GRAY}{hint}",
                size.1
            ))?;
        }
        donut.render(started.elapsed().as_secs_f32());
        console::print(&picture(&donut, size.0, size.1))?;
        match key.recv_timeout(FRAME) {
            Err(RecvTimeoutError::Timeout) => {}
            Ok(()) | Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_the_window_and_stays_round() {
        assert_eq!(fit(120, 30), (56, 28));
        assert_eq!(fit(40, 30), (40, 20));
        assert_eq!(fit(400, 200), (80, 40));
        assert_eq!(fit(1, 1), (0, 0));
    }

    #[test]
    fn a_tiny_window_does_not_panic() {
        let mut donut = Donut::new(0, 0);
        donut.render(1.0);
        picture(&donut, 1, 1);
    }
}
