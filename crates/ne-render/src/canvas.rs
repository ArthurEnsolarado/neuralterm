//! Drawing primitives over a `0x00RRGGBB` pixel buffer.

use ne_vt::mix;

/// A rectangle in pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn intersect(self, other: Rect) -> Rect {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        let right = (self.x + self.width).min(other.x + other.width);
        let bottom = (self.y + self.height).min(other.y + other.height);
        Rect::new(x, y, (right - x).max(0), (bottom - y).max(0))
    }

    pub fn is_empty(self) -> bool {
        self.width <= 0 || self.height <= 0
    }
}

/// Nothing is ever written outside `clip`.
pub struct Canvas<'a> {
    pixels: &'a mut [u32],
    width: i32,
    bounds: Rect,
    clip: Rect,
}

impl<'a> Canvas<'a> {
    pub fn new(pixels: &'a mut [u32], width: u32, height: u32) -> Self {
        let rows = pixels.len() / width.max(1) as usize;
        let bounds = Rect::new(0, 0, width as i32, (height as usize).min(rows) as i32);
        Self {
            pixels,
            width: width as i32,
            bounds,
            clip: bounds,
        }
    }

    pub fn bounds(&self) -> Rect {
        self.bounds
    }

    pub fn set_clip(&mut self, clip: Rect) {
        self.clip = clip.intersect(self.bounds);
    }

    pub fn fill(&mut self, area: Rect, color: u32) {
        let area = area.intersect(self.clip);
        if area.is_empty() {
            return;
        }
        for y in area.y..area.y + area.height {
            let start = (y * self.width + area.x) as usize;
            self.pixels[start..start + area.width as usize].fill(color);
        }
    }

    pub fn blend(&mut self, x: i32, y: i32, color: u32, alpha: u8) {
        let clip = self.clip;
        if alpha == 0
            || x < clip.x
            || y < clip.y
            || x >= clip.x + clip.width
            || y >= clip.y + clip.height
        {
            return;
        }
        let pixel = &mut self.pixels[(y * self.width + x) as usize];
        *pixel = mix(color, *pixel, alpha);
    }

    /// Paints `color` through a grayscale mask, such as a glyph.
    pub fn mask(&mut self, area: Rect, mask: &[u8], color: u32) {
        if area.intersect(self.clip).is_empty() {
            return;
        }
        for (row, line) in mask.chunks_exact(area.width as usize).enumerate() {
            for (col, alpha) in line.iter().enumerate() {
                self.blend(area.x + col as i32, area.y + row as i32, color, *alpha);
            }
        }
    }

    /// A filled circle with soft edges.
    pub fn circle(&mut self, cx: f32, cy: f32, radius: f32, color: u32) {
        let reach = radius.ceil() as i32 + 1;
        for y in cy as i32 - reach..=cy as i32 + reach {
            for x in cx as i32 - reach..=cx as i32 + reach {
                let distance = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
                let cover = (radius - distance + 0.5).clamp(0.0, 1.0);
                self.blend(x, y, color, (cover * 255.0) as u8);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_respects_the_clip() {
        let mut pixels = vec![0; 16];
        let mut canvas = Canvas::new(&mut pixels, 4, 4);
        canvas.set_clip(Rect::new(1, 1, 2, 2));
        canvas.fill(Rect::new(-5, -5, 100, 100), 7);
        let painted: Vec<usize> = (0..16).filter(|i| pixels[*i] == 7).collect();
        assert_eq!(painted, [5, 6, 9, 10]);
    }

    #[test]
    fn a_short_buffer_does_not_overflow() {
        let mut pixels = vec![0; 10];
        let mut canvas = Canvas::new(&mut pixels, 4, 4);
        canvas.fill(Rect::new(0, 0, 4, 4), 1);
        assert_eq!(canvas.bounds().height, 2);
    }
}
