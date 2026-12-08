//! Loads a monospaced system font and turns characters into bitmaps.

use std::path::PathBuf;

use swash::scale::{Render, ScaleContext, Source};
use swash::zeno::{Format, Placement};
use swash::{CacheKey, FontRef};

pub struct Font {
    data: Vec<u8>,
    offset: u32,
    key: CacheKey,
    context: ScaleContext,
}

#[derive(Debug, Clone, Copy)]
pub struct CellMetrics {
    pub width: u32,
    pub height: u32,
    /// Distance from the top of the cell to the text baseline.
    pub baseline: i32,
}

fn candidates() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        let windows = std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into());
        let fonts = PathBuf::from(windows).join("Fonts");
        ["CascadiaMono.ttf", "consola.ttf", "cour.ttf"]
            .into_iter()
            .map(|name| fonts.join(name))
            .collect()
    }
    #[cfg(not(windows))]
    {
        [
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
            "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
            "/usr/share/fonts/dejavu-sans-mono-fonts/DejaVuSansMono.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
        ]
        .into_iter()
        .map(PathBuf::from)
        .collect()
    }
}

impl Font {
    pub fn load_system() -> Result<Self, String> {
        for path in candidates() {
            let Ok(data) = std::fs::read(&path) else {
                continue;
            };
            let Some(font) = FontRef::from_index(&data, 0) else {
                continue;
            };
            let (offset, key) = (font.offset, font.key);
            return Ok(Self {
                data,
                offset,
                key,
                context: ScaleContext::new(),
            });
        }
        Err("no monospaced system font found".to_owned())
    }

    pub fn cell_metrics(&self, px: f32) -> CellMetrics {
        let font = FontRef {
            data: &self.data,
            offset: self.offset,
            key: self.key,
        };
        let metrics = font.metrics(&[]).scale(px);
        let advance = font
            .glyph_metrics(&[])
            .scale(px)
            .advance_width(font.charmap().map('M'));
        CellMetrics {
            width: advance.round().max(1.0) as u32,
            height: (metrics.ascent + metrics.descent + metrics.leading)
                .ceil()
                .max(1.0) as u32,
            baseline: metrics.ascent.round() as i32,
        }
    }

    /// Grayscale bitmap of `c`. `None` for characters with nothing to draw.
    pub fn rasterize(&mut self, c: char, px: f32) -> Option<(Placement, Vec<u8>)> {
        let font = FontRef {
            data: &self.data,
            offset: self.offset,
            key: self.key,
        };
        let glyph = font.charmap().map(c);
        let mut scaler = self.context.builder(font).size(px).hint(true).build();
        let image = Render::new(&[Source::Outline])
            .format(Format::Alpha)
            .render(&mut scaler, glyph)?;
        (image.placement.width > 0 && image.placement.height > 0)
            .then_some((image.placement, image.data))
    }
}
