//! Places glyph bitmaps in one texture, row by row ("shelf packing").

pub const ATLAS_SIZE: u32 = 1024;

#[derive(Debug, Default)]
pub struct Shelves {
    x: u32,
    y: u32,
    height: u32,
}

impl Shelves {
    /// Reserves `width` x `height` pixels. `None` when the atlas is full.
    pub fn place(&mut self, width: u32, height: u32) -> Option<(u32, u32)> {
        // One empty pixel between glyphs.
        let (w, h) = (width + 1, height + 1);
        if w > ATLAS_SIZE || h > ATLAS_SIZE {
            return None;
        }
        if self.x + w > ATLAS_SIZE {
            self.y += self.height;
            self.x = 0;
            self.height = 0;
        }
        if self.y + h > ATLAS_SIZE {
            return None;
        }
        let spot = (self.x, self.y);
        self.x += w;
        self.height = self.height.max(h);
        Some(spot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_side_by_side_then_wraps() {
        let mut shelves = Shelves::default();
        assert_eq!(shelves.place(9, 19), Some((0, 0)));
        assert_eq!(shelves.place(9, 9), Some((10, 0)));
        assert_eq!(shelves.place(ATLAS_SIZE - 1, 5), Some((0, 20)));
    }

    #[test]
    fn reports_a_full_atlas() {
        let mut shelves = Shelves::default();
        assert!(shelves.place(ATLAS_SIZE - 1, ATLAS_SIZE - 1).is_some());
        assert_eq!(shelves.place(1, 1), None);
        assert_eq!(Shelves::default().place(ATLAS_SIZE, 1), None);
    }
}
