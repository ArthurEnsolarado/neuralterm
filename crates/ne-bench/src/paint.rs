//! How long it takes to draw into memory, without a window.

use std::time::Instant;

use ne_render::{Chrome, Frame, Overlay, Painter};
use ne_vt::{Cell, Palette, Screen};

const RUNS: usize = 200;

fn screen(cols: usize, rows: usize, shift: usize) -> Screen {
    let palette = Palette::NEURAL_DARK;
    let cells = (0..cols * rows)
        .map(|i| Cell {
            c: char::from(b'!' + ((i + shift) % 90) as u8),
            fg: palette.ansi[1 + (i / cols + shift) % 7],
            bg: palette.background,
            style: 0,
        })
        .collect();
    Screen {
        cols,
        rows,
        cells,
        cursor: Some((0, 0)),
        scrolled: 0,
        history: 0,
    }
}

/// Median time in milliseconds of painting `frames` one after the other.
fn median(painter: &mut Painter, size: (u32, u32), frames: &[Screen; 2], keep: bool) -> f64 {
    let mut pixels = vec![0; (size.0 * size.1) as usize];
    let mut damage = Vec::new();
    let overlay = Overlay {
        focused: true,
        ..Overlay::default()
    };
    let mut times: Vec<f64> = (0..=RUNS)
        .map(|run| {
            let clock = Instant::now();
            painter.paint(
                &mut pixels,
                size,
                Frame {
                    screen: &frames[run % 2],
                    layer: None,
                    overlay,
                },
                keep,
                &mut damage,
            );
            clock.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    // The first frame fills the glyph cache.
    times.remove(0);
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

pub fn report() -> Result<(), String> {
    let mut painter = Painter::new(1.0, Chrome::NEURAL_DARK)?;
    println!("| Drawing (median of {RUNS}) | 110 x 30 | 240 x 60 |");
    println!("|---|---|---|");

    let mut full = Vec::new();
    let mut all_changed = Vec::new();
    let mut one_changed = Vec::new();
    for (cols, rows) in [(110, 30), (240, 60)] {
        let size = painter.window_size(cols as u16, rows as u16);
        let frames = [screen(cols, rows, 0), screen(cols, rows, 1)];
        full.push(median(&mut painter, size, &frames, false));
        painter.invalidate();
        all_changed.push(median(&mut painter, size, &frames, true));

        let mut typed = screen(cols, rows, 0);
        typed.cells[cols + 5].c = '@';
        painter.invalidate();
        one_changed.push(median(
            &mut painter,
            size,
            &[screen(cols, rows, 0), typed],
            true,
        ));
    }
    for (name, values) in [
        ("Whole window", full),
        ("Every character changed", all_changed),
        ("One character changed", one_changed),
    ] {
        println!("| {name} | {:.3} ms | {:.3} ms |", values[0], values[1]);
    }
    Ok(())
}
