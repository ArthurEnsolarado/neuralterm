//! Finds system fonts and turns characters into grayscale bitmaps.

use std::fs::File;
use std::path::{Path, PathBuf};

use memmap2::Mmap;
use swash::scale::{Render, ScaleContext, Source};
use swash::zeno::{Angle, Format, Transform};
use swash::{CacheKey, FontRef};

/// Families tried in order: regular, bold, italic and bold italic file names.
#[cfg(windows)]
const FAMILIES: &[[&str; 4]] = &[
    [
        "JetBrainsMono-Regular.ttf",
        "JetBrainsMono-Bold.ttf",
        "JetBrainsMono-Italic.ttf",
        "JetBrainsMono-BoldItalic.ttf",
    ],
    ["CascadiaMono.ttf", "", "CascadiaMonoItalic.ttf", ""],
    [
        "consola.ttf",
        "consolab.ttf",
        "consolai.ttf",
        "consolaz.ttf",
    ],
    ["cour.ttf", "courbd.ttf", "couri.ttf", "courbi.ttf"],
];

#[cfg(not(windows))]
const FAMILIES: &[[&str; 4]] = &[
    [
        "JetBrainsMono-Regular.ttf",
        "JetBrainsMono-Bold.ttf",
        "JetBrainsMono-Italic.ttf",
        "JetBrainsMono-BoldItalic.ttf",
    ],
    [
        "DejaVuSansMono.ttf",
        "DejaVuSansMono-Bold.ttf",
        "DejaVuSansMono-Oblique.ttf",
        "DejaVuSansMono-BoldOblique.ttf",
    ],
    [
        "LiberationMono-Regular.ttf",
        "LiberationMono-Bold.ttf",
        "LiberationMono-Italic.ttf",
        "LiberationMono-BoldItalic.ttf",
    ],
];

/// Used only for characters the main family does not have.
#[cfg(windows)]
const FALLBACKS: &[&str] = &[
    "seguisym.ttf",
    "seguiemj.ttf",
    "msgothic.ttc",
    "msyh.ttc",
    "malgun.ttf",
];

#[cfg(not(windows))]
const FALLBACKS: &[&str] = &[
    "DejaVuSans.ttf",
    "NotoSansSymbols2-Regular.ttf",
    "NotoSansCJK-Regular.ttc",
];

fn folders() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        let windows = std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into());
        let mut folders = vec![PathBuf::from(windows).join("Fonts")];
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            folders.push(PathBuf::from(local).join("Microsoft\\Windows\\Fonts"));
        }
        folders
    }
    #[cfg(not(windows))]
    {
        let mut folders: Vec<PathBuf> = [
            "/usr/share/fonts/truetype/jetbrains-mono",
            "/usr/share/fonts/truetype/dejavu",
            "/usr/share/fonts/truetype/liberation",
            "/usr/share/fonts/truetype/noto",
            "/usr/share/fonts/opentype/noto",
            "/usr/share/fonts/TTF",
            "/usr/share/fonts/noto",
            "/usr/share/fonts/dejavu-sans-mono-fonts",
        ]
        .into_iter()
        .map(PathBuf::from)
        .collect();
        if let Some(home) = std::env::var_os("HOME") {
            folders.push(PathBuf::from(home).join(".local/share/fonts"));
        }
        folders
    }
}

fn family_name(file: &str) -> &'static str {
    [
        ("JetBrains", "JetBrains Mono"),
        ("Cascadia", "Cascadia Mono"),
        ("consola", "Consolas"),
        ("cour", "Courier New"),
        ("DejaVu", "DejaVu Sans Mono"),
        ("Liberation", "Liberation Mono"),
    ]
    .into_iter()
    .find(|(start, _)| file.starts_with(start))
    .map_or("monospace", |(_, name)| name)
}

/// A font file mapped into memory, so only the parts used take RAM.
struct Face {
    data: Mmap,
    offset: u32,
    key: CacheKey,
}

impl Face {
    fn open(path: &Path) -> Option<Self> {
        let file = File::open(path).ok()?;
        // SAFETY: system font files are not rewritten while the terminal runs.
        let data = unsafe { Mmap::map(&file) }.ok()?;
        let (offset, key) = {
            let font = FontRef::from_index(&data, 0)?;
            (font.offset, font.key)
        };
        Some(Self { data, offset, key })
    }

    fn find(name: &str) -> Option<Self> {
        if name.is_empty() {
            return None;
        }
        folders()
            .iter()
            .find_map(|folder| Self::open(&folder.join(name)))
    }

    fn font(&self) -> FontRef<'_> {
        FontRef {
            data: &self.data,
            offset: self.offset,
            key: self.key,
        }
    }
}

/// A character bitmap, positioned from the left edge and the baseline.
#[derive(Debug)]
pub struct Glyph {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

/// Measures of the main font at a given size, in pixels.
#[derive(Debug, Clone, Copy)]
pub struct Metrics {
    pub advance: f32,
    pub ascent: f32,
    pub descent: f32,
}

pub struct Fonts {
    family: &'static str,
    regular: Face,
    bold: Option<Face>,
    italic: Option<Face>,
    bold_italic: Option<Face>,
    /// Opened the first time a character needs them.
    fallbacks: Vec<Option<Option<Face>>>,
    context: ScaleContext,
}

impl Fonts {
    pub fn load() -> Result<Self, String> {
        for [file, bold, italic, bold_italic] in FAMILIES {
            let Some(regular) = Face::find(file) else {
                continue;
            };
            return Ok(Self {
                family: family_name(file),
                regular,
                bold: Face::find(bold),
                italic: Face::find(italic),
                bold_italic: Face::find(bold_italic),
                fallbacks: FALLBACKS.iter().map(|_| None).collect(),
                context: ScaleContext::new(),
            });
        }
        Err("no monospaced system font found".to_owned())
    }

    pub fn family(&self) -> &'static str {
        self.family
    }

    pub fn metrics(&self, px: f32) -> Metrics {
        let font = self.regular.font();
        let metrics = font.metrics(&[]).scale(px);
        Metrics {
            advance: font
                .glyph_metrics(&[])
                .scale(px)
                .advance_width(font.charmap().map('M')),
            ascent: metrics.ascent,
            descent: metrics.descent,
        }
    }

    /// Bitmap of `c`, or `None` for characters with nothing to draw.
    pub fn rasterize(&mut self, c: char, bold: bool, italic: bool, px: f32) -> Option<Glyph> {
        let styled = match (bold, italic) {
            (true, true) => self.bold_italic.as_ref(),
            (true, false) => self.bold.as_ref(),
            (false, true) => self.italic.as_ref(),
            (false, false) => None,
        };
        let has = |face: &Face| face.font().charmap().map(c) != 0;

        // The styled face, then the regular one, then the first fallback that knows it.
        let (face, fake_bold, fake_italic) = if let Some(face) = styled.filter(|face| has(face)) {
            (face, false, false)
        } else if has(&self.regular) {
            (&self.regular, bold, italic)
        } else {
            let mut found = None;
            for (index, name) in FALLBACKS.iter().enumerate() {
                let face = self.fallbacks[index].get_or_insert_with(|| Face::find(name));
                if face.as_ref().is_some_and(has) {
                    found = Some(index);
                    break;
                }
            }
            match found.and_then(|index| self.fallbacks[index].as_ref()?.as_ref()) {
                Some(face) => (face, false, false),
                // Nobody has it: the main font's "missing" box.
                None => (&self.regular, false, false),
            }
        };

        let font = face.font();
        let glyph = font.charmap().map(c);
        let mut scaler = self.context.builder(font).size(px).hint(true).build();
        let mut render = Render::new(&[Source::Outline]);
        render.format(Format::Alpha);
        if fake_bold {
            render.embolden(px / 28.0);
        }
        if fake_italic {
            render.transform(Some(Transform::skew(
                Angle::from_degrees(12.0),
                Angle::from_degrees(0.0),
            )));
        }
        let image = render.render(&mut scaler, glyph)?;
        let placement = image.placement;
        (placement.width > 0 && placement.height > 0).then_some(Glyph {
            left: placement.left,
            top: placement.top,
            width: placement.width,
            height: placement.height,
            data: image.data,
        })
    }
}
