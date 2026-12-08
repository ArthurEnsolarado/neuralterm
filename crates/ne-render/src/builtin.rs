//! Lines, blocks and prompt arrows drawn by code, so they join without gaps in any font.

/// Weights of the four arms of each character from U+2500 to U+257F, as left, right, up, down.
/// 0 is none, 1 thin, 2 thick, 3 double. Dashes, rounded corners and diagonals are `0000`.
#[rustfmt::skip]
const ARMS: [&str; 128] = [
    "1100", "2200", "0011", "0022", "0000", "0000", "0000", "0000",
    "0000", "0000", "0000", "0000", "0101", "0201", "0102", "0202",
    "1001", "2001", "1002", "2002", "0110", "0210", "0120", "0220",
    "1010", "2010", "1020", "2020", "0111", "0211", "0121", "0112",
    "0122", "0221", "0212", "0222", "1011", "2011", "1021", "1012",
    "1022", "2021", "2012", "2022", "1101", "2101", "1201", "2201",
    "1102", "2102", "1202", "2202", "1110", "2110", "1210", "2210",
    "1120", "2120", "1220", "2220", "1111", "2111", "1211", "2211",
    "1121", "1112", "1122", "2121", "1221", "2112", "1212", "2221",
    "2212", "2122", "1222", "2222", "0000", "0000", "0000", "0000",
    "3300", "0033", "0301", "0103", "0303", "3001", "1003", "3003",
    "0310", "0130", "0330", "3010", "1030", "3030", "0311", "0133",
    "0333", "3011", "1033", "3033", "3301", "1103", "3303", "3310",
    "1130", "3330", "3311", "1133", "3333", "0000", "0000", "0000",
    "0000", "0000", "0000", "0000", "1000", "0010", "0100", "0001",
    "2000", "0020", "0200", "0002", "1200", "0012", "2100", "0021",
];

struct Mask {
    width: i32,
    height: i32,
    pixels: Vec<u8>,
}

impl Mask {
    fn fill(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, alpha: u8) {
        for y in y0.max(0)..y1.min(self.height) {
            for x in x0.max(0)..x1.min(self.width) {
                let pixel = &mut self.pixels[(y * self.width + x) as usize];
                *pixel = (*pixel).max(alpha);
            }
        }
    }

    /// Fills where `inside` is true, smoothing edges with 4 x 4 samples per pixel.
    fn shape(&mut self, inside: impl Fn(f32, f32) -> bool) {
        for y in 0..self.height {
            for x in 0..self.width {
                let mut hits = 0u32;
                for sy in 0..4 {
                    for sx in 0..4 {
                        let px = x as f32 + (sx as f32 + 0.5) / 4.0;
                        let py = y as f32 + (sy as f32 + 0.5) / 4.0;
                        hits += u32::from(inside(px, py));
                    }
                }
                let alpha = (hits * 255 / 16) as u8;
                self.fill(x, y, x + 1, y + 1, alpha);
            }
        }
    }

    fn stroke(&mut self, from: (f32, f32), to: (f32, f32), thickness: f32) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let length = (dx * dx + dy * dy).max(f32::EPSILON);
        self.shape(|x, y| {
            let t = (((x - from.0) * dx + (y - from.1) * dy) / length).clamp(0.0, 1.0);
            (x - from.0 - t * dx).hypot(y - from.1 - t * dy) <= thickness / 2.0
        });
    }
}

/// Mask of `width` x `height` for `c`, or `None` when the font should draw it.
pub fn draw(c: char, width: u32, height: u32) -> Option<Vec<u8>> {
    let mut mask = Mask {
        width: width as i32,
        height: height as i32,
        pixels: vec![0; (width * height) as usize],
    };
    match c {
        '\u{2500}'..='\u{257f}' => box_drawing(&mut mask, c),
        '\u{2580}'..='\u{259f}' => block(&mut mask, c),
        '\u{e0a0}' | '\u{e0b0}'..='\u{e0b3}' => powerline(&mut mask, c),
        _ => return None,
    }
    Some(mask.pixels)
}

fn box_drawing(mask: &mut Mask, c: char) {
    let (w, h) = (mask.width, mask.height);
    let thin = (h / 14).max(1);
    let (cx, cy) = (w / 2, h / 2);
    let (fw, fh) = (w as f32, h as f32);

    match c {
        // Dashed lines.
        '\u{2504}'..='\u{250b}' | '\u{254c}'..='\u{254f}' => {
            let code = c as u32;
            let (dashes, index) = match code {
                0x2504..=0x2507 => (3, code - 0x2504),
                0x2508..=0x250b => (4, code - 0x2508),
                _ => (2, code - 0x254c),
            };
            let thick = if index % 2 == 1 { thin * 2 } else { thin };
            let vertical = index >= 2;
            let length = if vertical { h } else { w };
            for dash in 0..dashes {
                let start = dash * length / dashes;
                let end = start + (length / dashes * 2 / 3).max(1);
                if vertical {
                    mask.fill(cx - thick / 2, start, cx - thick / 2 + thick, end, 255);
                } else {
                    mask.fill(start, cy - thick / 2, end, cy - thick / 2 + thick, 255);
                }
            }
        }
        // Rounded corners: a quarter circle joined to straight ends.
        '\u{256d}'..='\u{2570}' => {
            let right = matches!(c, '\u{256d}' | '\u{2570}');
            let down = matches!(c, '\u{256d}' | '\u{256e}');
            let (mx, my) = (
                (cx - thin / 2) as f32 + thin as f32 / 2.0,
                (cy - thin / 2) as f32 + thin as f32 / 2.0,
            );
            let radius = mx.min(my).min(fw - mx);
            let (sx, sy) = (
                if right { 1.0 } else { -1.0 },
                if down { 1.0 } else { -1.0 },
            );
            let (ox, oy) = (mx + sx * radius, my + sy * radius);
            let half = thin as f32 / 2.0;
            mask.shape(|x, y| {
                let in_corner = (x - ox) * sx <= 0.0 && (y - oy) * sy <= 0.0;
                if in_corner {
                    ((x - ox).hypot(y - oy) - radius).abs() <= half
                } else {
                    ((x - mx).abs() <= half && (y - oy) * sy > 0.0)
                        || ((y - my).abs() <= half && (x - ox) * sx > 0.0)
                }
            });
        }
        // Diagonals.
        '\u{2571}'..='\u{2573}' => {
            if c != '\u{2572}' {
                mask.stroke((0.0, fh), (fw, 0.0), thin as f32);
            }
            if c != '\u{2571}' {
                mask.stroke((0.0, 0.0), (fw, fh), thin as f32);
            }
        }
        _ => arms(mask, c, thin),
    }
}

fn arms(mask: &mut Mask, c: char, thin: i32) {
    let table = ARMS[(c as u32 - 0x2500) as usize].as_bytes();
    let [left, right, up, down] = [0, 1, 2, 3].map(|i| table[i] - b'0');
    let (w, h) = (mask.width, mask.height);
    let (cx, cy) = (w / 2 - thin / 2, h / 2 - thin / 2);
    let gap = thin.max(1);
    let thickness = |weight: u8| if weight == 2 { thin * 2 } else { thin };

    // Single and thick arms run from an edge to just past the center.
    let across = thickness(left.max(right).min(2));
    let along = thickness(up.max(down).min(2));
    if matches!(left, 1 | 2) {
        let t = thickness(left);
        mask.fill(0, h / 2 - t / 2, cx + along, h / 2 - t / 2 + t, 255);
    }
    if matches!(right, 1 | 2) {
        let t = thickness(right);
        mask.fill(cx, h / 2 - t / 2, w, h / 2 - t / 2 + t, 255);
    }
    if matches!(up, 1 | 2) {
        let t = thickness(up);
        mask.fill(w / 2 - t / 2, 0, w / 2 - t / 2 + t, cy + across, 255);
    }
    if matches!(down, 1 | 2) {
        let t = thickness(down);
        mask.fill(w / 2 - t / 2, cy, w / 2 - t / 2 + t, h, 255);
    }

    // Double arms are two strokes; each stops where it meets the crossing pair.
    for side in [-1, 1] {
        let line = |center: i32| center + side * gap;
        if left == 3 || right == 3 {
            let y = line(cy);
            let (near, far) = if side < 0 { (up, down) } else { (down, up) };
            let stop = |toward: i32| {
                if near == 3 {
                    cx + toward * gap
                } else if far == 3 {
                    cx - toward * gap
                } else {
                    cx
                }
            };
            if left == 3 {
                mask.fill(0, y, stop(-1) + thin, y + thin, 255);
            }
            if right == 3 {
                mask.fill(stop(1), y, w, y + thin, 255);
            }
        }
        if up == 3 || down == 3 {
            let x = line(cx);
            let (near, far) = if side < 0 {
                (left, right)
            } else {
                (right, left)
            };
            let stop = |toward: i32| {
                if near == 3 {
                    cy + toward * gap
                } else if far == 3 {
                    cy - toward * gap
                } else {
                    cy
                }
            };
            if up == 3 {
                mask.fill(x, 0, x + thin, stop(-1) + thin, 255);
            }
            if down == 3 {
                mask.fill(x, stop(1), x + thin, h, 255);
            }
        }
    }
}

fn block(mask: &mut Mask, c: char) {
    let (w, h) = (mask.width, mask.height);
    let eighth_x = |n: i32| (w * n + 4) / 8;
    let eighth_y = |n: i32| (h * n + 4) / 8;
    let (hx, hy) = (eighth_x(4), eighth_y(4));
    let code = c as u32 as i32;

    match code {
        0x2580 => mask.fill(0, 0, w, hy, 255),
        // Lower one eighth up to the full block.
        0x2581..=0x2588 => mask.fill(0, h - eighth_y(code - 0x2580), w, h, 255),
        // Left seven eighths down to one.
        0x2589..=0x258f => mask.fill(0, 0, eighth_x(0x2590 - code), h, 255),
        0x2590 => mask.fill(hx, 0, w, h, 255),
        0x2591..=0x2593 => mask.fill(0, 0, w, h, (64 * (code - 0x2590)) as u8),
        0x2594 => mask.fill(0, 0, w, eighth_y(1).max(1), 255),
        0x2595 => mask.fill(w - eighth_x(1).max(1), 0, w, h, 255),
        _ => {
            // Quadrants: upper left, upper right, lower left, lower right.
            let quadrants: u8 = match code {
                0x2596 => 0b0010,
                0x2597 => 0b0001,
                0x2598 => 0b1000,
                0x2599 => 0b1011,
                0x259a => 0b1001,
                0x259b => 0b1110,
                0x259c => 0b1101,
                0x259d => 0b0100,
                0x259e => 0b0110,
                _ => 0b0111,
            };
            for (bit, x0, y0, x1, y1) in [
                (0b1000, 0, 0, hx, hy),
                (0b0100, hx, 0, w, hy),
                (0b0010, 0, hy, hx, h),
                (0b0001, hx, hy, w, h),
            ] {
                if quadrants & bit != 0 {
                    mask.fill(x0, y0, x1, y1, 255);
                }
            }
        }
    }
}

fn powerline(mask: &mut Mask, c: char) {
    let (w, h) = (mask.width as f32, mask.height as f32);
    let thin = (h / 14.0).max(1.0);
    match c {
        // Branch symbol.
        '\u{e0a0}' => {
            let r = w * 0.16;
            let (trunk, branch) = (w * 0.3, w * 0.75);
            let (top, bottom, side) = (h * 0.24, h * 0.76, h * 0.34);
            mask.stroke((trunk, top), (trunk, bottom), thin);
            mask.stroke((branch, side), (branch, h * 0.45), thin);
            mask.stroke((branch, h * 0.45), (trunk, h * 0.62), thin);
            for (x, y) in [(trunk, top), (trunk, bottom), (branch, side)] {
                mask.shape(|px, py| (px - x).hypot(py - y) <= r);
            }
        }
        // Solid arrows.
        '\u{e0b0}' => mask.shape(|x, y| x / w <= 1.0 - (2.0 * y / h - 1.0).abs()),
        '\u{e0b2}' => mask.shape(|x, y| 1.0 - x / w <= 1.0 - (2.0 * y / h - 1.0).abs()),
        // Thin arrows.
        '\u{e0b1}' => {
            mask.stroke((0.0, 0.0), (w - 1.0, h / 2.0), thin);
            mask.stroke((w - 1.0, h / 2.0), (0.0, h), thin);
        }
        _ => {
            mask.stroke((w, 0.0), (1.0, h / 2.0), thin);
            mask.stroke((1.0, h / 2.0), (w, h), thin);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: u32 = 8;
    const H: u32 = 16;

    fn on(mask: &[u8], x: u32, y: u32) -> bool {
        mask[(y * W + x) as usize] > 0
    }

    #[test]
    fn straight_lines_reach_both_edges() {
        let horizontal = draw('─', W, H).unwrap();
        assert!(on(&horizontal, 0, 8) && on(&horizontal, W - 1, 8));
        let vertical = draw('│', W, H).unwrap();
        assert!(on(&vertical, 4, 0) && on(&vertical, 4, H - 1));
    }

    #[test]
    fn a_corner_only_has_its_two_arms() {
        let corner = draw('┌', W, H).unwrap();
        assert!(on(&corner, W - 1, 8) && on(&corner, 4, H - 1));
        assert!(!on(&corner, 0, 8) && !on(&corner, 4, 0));
    }

    #[test]
    fn a_double_cross_is_hollow_in_the_middle() {
        let cross = draw('╬', W, H).unwrap();
        assert!(!on(&cross, 4, 8));
        assert!(on(&cross, 3, 0) && on(&cross, 5, 0));
    }

    #[test]
    fn every_character_in_range_draws_without_panic() {
        for code in (0x2500..=0x259f).chain([0xe0a0, 0xe0b0, 0xe0b1, 0xe0b2, 0xe0b3]) {
            let c = char::from_u32(code).unwrap();
            for (w, h) in [(1, 1), (7, 16), (20, 40)] {
                let mask = draw(c, w, h).unwrap();
                assert_eq!(mask.len(), (w * h) as usize);
            }
        }
    }

    #[test]
    fn letters_are_left_to_the_font() {
        assert!(draw('a', W, H).is_none());
    }
}
