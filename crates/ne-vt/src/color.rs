//! Terminal colors, written as `0x00RRGGBB`.

use alacritty_terminal::term::color::Colors;
use alacritty_terminal::vte::ansi::{Color, Rgb};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub foreground: u32,
    /// Default foreground of bold text.
    pub bold_foreground: u32,
    pub background: u32,
    pub cursor: u32,
    pub selection: u32,
    pub ansi: [u32; 16],
}

impl Palette {
    pub const NEURAL_DARK: Palette = Palette {
        foreground: 0x00c9_d4f0,
        bold_foreground: 0x00ee_f3ff,
        background: 0x000b_1020,
        cursor: 0x005b_9dff,
        selection: 0x0024_407a,
        ansi: [
            0x0015_1b2e,
            0x00f7_768e,
            0x007e_e0a1,
            0x00e5_c07b,
            0x005b_9dff,
            0x00b8_94f6,
            0x0056_d4e0,
            0x00c9_d4f0,
            // Bright black. Shells print real text with it, so it has to be readable.
            0x0076_83a3,
            0x00ff_9aa8,
            0x00a3_f0bf,
            0x00f0_d598,
            0x0082_b4ff,
            0x00cf_b2fa,
            0x0086_e3ec,
            0x00ee_f3ff,
        ],
    };

    /// Color of an entry in the terminal's color table: the 256 colors, then the special ones.
    pub fn table(&self, index: usize) -> u32 {
        match index {
            0..16 => self.ansi[index],
            // 6 x 6 x 6 color cube.
            16..232 => {
                let level = |step: usize| if step == 0 { 0 } else { 55 + 40 * step as u32 };
                let n = index - 16;
                level(n / 36) << 16 | level(n / 6 % 6) << 8 | level(n % 6)
            }
            // Gray ramp.
            232..256 => (8 + 10 * (index as u32 - 232)) * 0x0001_0101,
            256 => self.foreground,
            257 => self.background,
            258 => self.cursor,
            // Dim versions of the first eight.
            259..267 => dim(self.ansi[index - 259], self.background),
            267 => self.bold_foreground,
            _ => dim(self.foreground, self.background),
        }
    }

    /// Like [`Palette::table`], honoring colors changed by the running program.
    pub(crate) fn lookup(&self, index: usize, overrides: &Colors) -> u32 {
        overrides[index].map_or_else(|| self.table(index), pack)
    }

    pub(crate) fn resolve(&self, color: Color, overrides: &Colors) -> u32 {
        match color {
            Color::Spec(rgb) => pack(rgb),
            Color::Indexed(index) => self.lookup(usize::from(index), overrides),
            Color::Named(name) => self.lookup(name as usize, overrides),
        }
    }
}

pub(crate) fn pack(rgb: Rgb) -> u32 {
    u32::from(rgb.r) << 16 | u32::from(rgb.g) << 8 | u32::from(rgb.b)
}

pub(crate) fn unpack(color: u32) -> Rgb {
    Rgb {
        r: (color >> 16) as u8,
        g: (color >> 8) as u8,
        b: color as u8,
    }
}

/// Mixes `front` over `back`. `alpha` goes from 0 (only `back`) to 255 (only `front`).
pub fn mix(front: u32, back: u32, alpha: u8) -> u32 {
    let alpha = u32::from(alpha);
    let channel = |shift: u32| {
        let (f, b) = ((front >> shift) & 0xff, (back >> shift) & 0xff);
        ((f * alpha + b * (255 - alpha) + 127) / 255) << shift
    };
    channel(16) | channel(8) | channel(0)
}

pub(crate) fn dim(color: u32, background: u32) -> u32 {
    mix(color, background, 170)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cube_and_gray_ramp() {
        let palette = Palette::NEURAL_DARK;
        assert_eq!(palette.table(16), 0x0000_0000);
        assert_eq!(palette.table(196), 0x00ff_0000);
        assert_eq!(palette.table(231), 0x00ff_ffff);
        assert_eq!(palette.table(232), 0x0008_0808);
        assert_eq!(palette.table(255), 0x00ee_eeee);
    }

    #[test]
    fn mix_ends_are_exact() {
        assert_eq!(mix(0x00ff_8000, 0x0000_0000, 255), 0x00ff_8000);
        assert_eq!(mix(0x00ff_8000, 0x0012_3456, 0), 0x0012_3456);
    }
}
