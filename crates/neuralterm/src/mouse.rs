//! Mouse math: reports for programs, window edges and click counting.

use std::time::{Duration, Instant};

use winit::keyboard::ModifiersState;
use winit::window::ResizeDirection;

/// Button codes of the xterm mouse protocol.
pub const LEFT: u8 = 0;
pub const MIDDLE: u8 = 1;
pub const RIGHT: u8 = 2;
pub const NONE: u8 = 3;
pub const WHEEL_UP: u8 = 64;
pub const WHEEL_DOWN: u8 = 65;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Press,
    Release,
    Move,
}

/// Bytes that tell a program about a mouse event on a cell.
pub fn report(
    button: u8,
    action: Action,
    (col, row): (usize, usize),
    mods: ModifiersState,
    sgr: bool,
) -> Option<Vec<u8>> {
    let mut code = button
        + 4 * u8::from(mods.shift_key())
        + 8 * u8::from(mods.alt_key())
        + 16 * u8::from(mods.control_key());
    if action == Action::Move {
        code += 32;
    }
    if sgr {
        let end = if action == Action::Release { 'm' } else { 'M' };
        return Some(format!("\x1b[<{code};{};{}{end}", col + 1, row + 1).into_bytes());
    }
    // The old encoding has one byte per number and cannot say which button was released.
    if action == Action::Release {
        code = code - button + NONE;
    }
    let byte = |value: usize| u8::try_from(value + 32).ok();
    Some(vec![
        0x1b,
        b'[',
        b'M',
        byte(usize::from(code))?,
        byte(col + 1)?,
        byte(row + 1)?,
    ])
}

/// The window edge or corner under a pixel, for resizing a borderless window.
pub fn resize_edge(
    (x, y): (f64, f64),
    (width, height): (u32, u32),
    margin: f64,
) -> Option<ResizeDirection> {
    let west = x < margin;
    let east = x >= f64::from(width) - margin;
    let north = y < margin;
    let south = y >= f64::from(height) - margin;
    Some(match (north, south, west, east) {
        (true, _, true, _) => ResizeDirection::NorthWest,
        (true, _, _, true) => ResizeDirection::NorthEast,
        (_, true, true, _) => ResizeDirection::SouthWest,
        (_, true, _, true) => ResizeDirection::SouthEast,
        (true, ..) => ResizeDirection::North,
        (_, true, ..) => ResizeDirection::South,
        (_, _, true, _) => ResizeDirection::West,
        (_, _, _, true) => ResizeDirection::East,
        _ => return None,
    })
}

/// Tells single, double and triple clicks apart.
#[derive(Debug, Default)]
pub struct Clicks {
    last: Option<(Instant, (usize, usize))>,
    count: u8,
}

impl Clicks {
    const WINDOW: Duration = Duration::from_millis(400);

    pub fn press(&mut self, at: (usize, usize), now: Instant) -> u8 {
        let again = self
            .last
            .is_some_and(|(time, cell)| cell == at && now - time <= Self::WINDOW);
        self.count = if again { self.count % 3 + 1 } else { 1 };
        self.last = Some((now, at));
        self.count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: ModifiersState = ModifiersState::empty();

    #[test]
    fn sgr_reports() {
        assert_eq!(
            report(LEFT, Action::Press, (0, 0), PLAIN, true),
            Some(b"\x1b[<0;1;1M".to_vec())
        );
        assert_eq!(
            report(RIGHT, Action::Release, (9, 4), PLAIN, true),
            Some(b"\x1b[<2;10;5m".to_vec())
        );
        assert_eq!(
            report(LEFT, Action::Move, (1, 1), ModifiersState::CONTROL, true),
            Some(b"\x1b[<48;2;2M".to_vec())
        );
        assert_eq!(
            report(WHEEL_DOWN, Action::Press, (0, 0), PLAIN, true),
            Some(b"\x1b[<65;1;1M".to_vec())
        );
    }

    #[test]
    fn old_reports_have_a_size_limit() {
        assert_eq!(
            report(LEFT, Action::Release, (0, 0), PLAIN, false),
            Some(vec![0x1b, b'[', b'M', 35, 33, 33])
        );
        assert_eq!(report(LEFT, Action::Press, (300, 0), PLAIN, false), None);
    }

    #[test]
    fn edges_and_corners() {
        let size = (100, 50);
        assert_eq!(
            resize_edge((1.0, 1.0), size, 6.0),
            Some(ResizeDirection::NorthWest)
        );
        assert_eq!(
            resize_edge((99.0, 25.0), size, 6.0),
            Some(ResizeDirection::East)
        );
        assert_eq!(
            resize_edge((50.0, 49.0), size, 6.0),
            Some(ResizeDirection::South)
        );
        assert_eq!(resize_edge((50.0, 25.0), size, 6.0), None);
    }

    #[test]
    fn counts_up_to_triple_clicks() {
        let mut clicks = Clicks::default();
        let start = Instant::now();
        let soon = |n: u64| start + Duration::from_millis(100 * n);
        assert_eq!(clicks.press((1, 1), soon(0)), 1);
        assert_eq!(clicks.press((1, 1), soon(1)), 2);
        assert_eq!(clicks.press((1, 1), soon(2)), 3);
        assert_eq!(clicks.press((1, 1), soon(3)), 1);
        assert_eq!(clicks.press((2, 1), soon(4)), 1);
        assert_eq!(clicks.press((2, 1), soon(20)), 1);
    }
}
