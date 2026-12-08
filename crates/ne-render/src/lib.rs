//! Paints a terminal screen into a pixel buffer, on the CPU, redrawing only what changed.

mod builtin;
mod canvas;
mod font;

#[cfg(test)]
mod tests;

use std::collections::HashMap;

use canvas::Canvas;
use font::{Fonts, Glyph};
use ne_vt::{Cell, Screen, mix, style};

pub use canvas::Rect;

/// Logical sizes, multiplied by the display scale.
const FONT_SIZE: f32 = 13.0;
const LINE_HEIGHT: f32 = 1.25;
const PADDING_TOP: f32 = 24.0;
const PADDING_SIDE: f32 = 16.0;
const PADDING_BOTTOM: f32 = 12.0;
const DOT_RADIUS: f32 = 6.0;
const DOT_SPACING: f32 = 20.0;
const DOT_CENTER_Y: f32 = 12.0;
const DOT_RIGHT: f32 = 16.0;

/// Colors of what the terminal draws around the text.
#[derive(Debug, Clone, Copy)]
pub struct Chrome {
    pub background: u32,
    pub cursor: u32,
    /// Window buttons at rest.
    pub dot: u32,
    /// Hover colors of minimize, maximize and close.
    pub minimize: u32,
    pub maximize: u32,
    pub close: u32,
    pub scroll_marker: u32,
}

impl Chrome {
    pub const NEURAL_DARK: Chrome = Chrome {
        background: 0x000b_1020,
        cursor: 0x005b_9dff,
        dot: 0x003a_4466,
        minimize: 0x00e5_c07b,
        maximize: 0x007e_e0a1,
        close: 0x00f7_768e,
        scroll_marker: 0x0076_83a3,
    };
}

/// A window button, from left to right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Minimize,
    Maximize,
    Close,
}

const BUTTONS: [Button; 3] = [Button::Minimize, Button::Maximize, Button::Close];

/// Things drawn on top of the text, which never reach the shell.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Overlay {
    pub focused: bool,
    pub hovered: Option<Button>,
    /// Show where the view is in the history.
    pub scroll_marker: bool,
    /// A 1px window border, for systems that do not draw one.
    pub border: Option<u32>,
}

pub struct Painter {
    fonts: Fonts,
    glyphs: HashMap<(char, bool, bool), Option<Glyph>>,
    shapes: HashMap<char, Option<Vec<u8>>>,
    chrome: Chrome,
    scale: f32,
    cell_width: i32,
    cell_height: i32,
    baseline: i32,
    /// What is on screen now, to find what changed.
    shown: Vec<Cell>,
    shown_cols: usize,
    shown_size: (u32, u32),
    shown_cursor: Option<(usize, usize)>,
    shown_overlay: Overlay,
    shown_scroll: (usize, usize),
}

impl Painter {
    pub fn new(scale: f64, chrome: Chrome) -> Result<Self, String> {
        let mut painter = Self {
            fonts: Fonts::load()?,
            glyphs: HashMap::new(),
            shapes: HashMap::new(),
            chrome,
            scale: 1.0,
            cell_width: 1,
            cell_height: 1,
            baseline: 0,
            shown: Vec::new(),
            shown_cols: 0,
            shown_size: (0, 0),
            shown_cursor: None,
            shown_overlay: Overlay::default(),
            shown_scroll: (0, 0),
        };
        painter.set_scale(scale);
        Ok(painter)
    }

    pub fn set_scale(&mut self, scale: f64) {
        self.scale = scale as f32;
        let px = FONT_SIZE * self.scale;
        let metrics = self.fonts.metrics(px);
        let natural = metrics.ascent + metrics.descent;
        self.cell_width = metrics.advance.round().max(1.0) as i32;
        self.cell_height = (px * LINE_HEIGHT).max(natural).round().max(1.0) as i32;
        self.baseline = ((self.cell_height as f32 - natural) / 2.0 + metrics.ascent).round() as i32;
        self.glyphs.clear();
        self.shapes.clear();
        self.invalidate();
    }

    /// Forces the next [`Painter::paint`] to draw everything.
    pub fn invalidate(&mut self) {
        self.shown.clear();
    }

    fn scaled(&self, logical: f32) -> i32 {
        (logical * self.scale).round() as i32
    }

    pub fn cell_size(&self) -> (u16, u16) {
        (self.cell_width as u16, self.cell_height as u16)
    }

    /// Height of the strip above the text, used to move the window.
    pub fn top_padding(&self) -> i32 {
        self.scaled(PADDING_TOP)
    }

    /// Window size, in pixels, that fits exactly this many columns and rows.
    pub fn window_size(&self, cols: u16, rows: u16) -> (u32, u32) {
        let width = i32::from(cols) * self.cell_width + 2 * self.scaled(PADDING_SIDE);
        let height = i32::from(rows) * self.cell_height
            + self.scaled(PADDING_TOP)
            + self.scaled(PADDING_BOTTOM);
        (width as u32, height as u32)
    }

    /// Columns and rows that fit in a window.
    pub fn grid_size(&self, width: u32, height: u32) -> (u16, u16) {
        let cols = (width as i32 - 2 * self.scaled(PADDING_SIDE)) / self.cell_width;
        let rows = (height as i32 - self.scaled(PADDING_TOP) - self.scaled(PADDING_BOTTOM))
            / self.cell_height;
        (
            cols.clamp(2, i32::from(u16::MAX)) as u16,
            rows.clamp(1, i32::from(u16::MAX)) as u16,
        )
    }

    /// Column, row and "right half" under a pixel, clamped to the grid.
    pub fn cell_at(&self, x: f64, y: f64, cols: usize, rows: usize) -> (usize, usize, bool) {
        let x = x as i32 - self.scaled(PADDING_SIDE);
        let y = y as i32 - self.scaled(PADDING_TOP);
        let col = (x / self.cell_width).clamp(0, cols.saturating_sub(1) as i32);
        let row = (y / self.cell_height).clamp(0, rows.saturating_sub(1) as i32);
        let right_half = x - col * self.cell_width >= self.cell_width / 2;
        (col as usize, row as usize, right_half)
    }

    fn dot_center(&self, button: Button, width: u32) -> (f32, f32) {
        let from_right = match button {
            Button::Close => 0.0,
            Button::Maximize => 1.0,
            Button::Minimize => 2.0,
        };
        let x = width as f32 - (DOT_RIGHT + DOT_RADIUS + from_right * DOT_SPACING) * self.scale;
        (x, DOT_CENTER_Y * self.scale)
    }

    /// The window button under a pixel.
    pub fn button_at(&self, x: f64, y: f64, width: u32) -> Option<Button> {
        let reach = DOT_SPACING / 2.0 * self.scale;
        BUTTONS.into_iter().find(|button| {
            let (cx, cy) = self.dot_center(*button, width);
            (x as f32 - cx).abs() <= reach && (y as f32 - cy).abs() <= reach
        })
    }

    fn cell_rect(&self, col: usize, row: usize, cells: usize) -> Rect {
        Rect::new(
            self.scaled(PADDING_SIDE) + col as i32 * self.cell_width,
            self.scaled(PADDING_TOP) + row as i32 * self.cell_height,
            cells as i32 * self.cell_width,
            self.cell_height,
        )
    }

    fn glyph(&mut self, c: char, bold: bool, italic: bool) -> Option<&Glyph> {
        // Keeps memory bounded when a program prints a huge variety of characters.
        if self.glyphs.len() > 4096 {
            self.glyphs.clear();
        }
        let px = FONT_SIZE * self.scale;
        let fonts = &mut self.fonts;
        self.glyphs
            .entry((c, bold, italic))
            .or_insert_with(|| fonts.rasterize(c, bold, italic, px))
            .as_ref()
    }

    fn paint_character(
        &mut self,
        canvas: &mut Canvas,
        cell: Cell,
        col: usize,
        row: usize,
        color: u32,
    ) {
        let wide = cell.style & style::WIDE != 0;
        let area = self.cell_rect(col, row, if wide { 2 } else { 1 });

        if cell.c != ' ' {
            let (width, height) = (area.width as u32, area.height as u32);
            let shape = self
                .shapes
                .entry(cell.c)
                .or_insert_with(|| builtin::draw(cell.c, width, height));
            if let Some(mask) = shape {
                canvas.mask(area, mask, color);
            } else {
                let (x, baseline) = (area.x, area.y + self.baseline);
                let bold = cell.style & style::BOLD != 0;
                let italic = cell.style & style::ITALIC != 0;
                if let Some(glyph) = self.glyph(cell.c, bold, italic) {
                    let at = Rect::new(
                        x + glyph.left,
                        baseline - glyph.top,
                        glyph.width as i32,
                        glyph.height as i32,
                    );
                    canvas.mask(at, &glyph.data, color);
                }
            }
        }

        let thickness = self.scaled(1.0).max(1);
        if cell.style & style::UNDERLINE != 0 {
            let y = (area.y + self.baseline + 2 * thickness).min(area.y + area.height - thickness);
            canvas.fill(Rect::new(area.x, y, area.width, thickness), color);
        }
        if cell.style & style::STRIKEOUT != 0 {
            let y = area.y + area.height / 2;
            canvas.fill(Rect::new(area.x, y, area.width, thickness), color);
        }
    }

    /// Repaints columns `first..=last` of one row and returns the area touched.
    fn paint_span(
        &mut self,
        canvas: &mut Canvas,
        screen: &Screen,
        overlay: Overlay,
        row: usize,
        first: usize,
        last: usize,
    ) -> Rect {
        let area = self.cell_rect(first, row, last - first + 1);
        canvas.set_clip(area);
        let line = &screen.cells[row * screen.cols..(row + 1) * screen.cols];
        let cursor = screen
            .cursor
            .filter(|(_, cursor_row)| *cursor_row == row)
            .map(|(col, _)| col);

        for (col, cell) in line.iter().enumerate().take(last + 1).skip(first) {
            canvas.fill(self.cell_rect(col, row, 1), cell.bg);
        }
        if let Some(col) = cursor {
            let wide = line[col].style & style::WIDE != 0;
            let block = self.cell_rect(col, row, if wide { 2 } else { 1 });
            if overlay.focused {
                canvas.fill(block, self.chrome.cursor);
            } else {
                // Outline only while the window is not focused.
                let t = self.scaled(1.0).max(1);
                for edge in [
                    Rect::new(block.x, block.y, block.width, t),
                    Rect::new(block.x, block.y + block.height - t, block.width, t),
                    Rect::new(block.x, block.y, t, block.height),
                    Rect::new(block.x + block.width - t, block.y, t, block.height),
                ] {
                    canvas.fill(edge, self.chrome.cursor);
                }
            }
        }

        // One column of margin on each side, for glyphs that spill over their cell.
        let from = first.saturating_sub(1);
        let to = (last + 1).min(screen.cols - 1);
        for (col, &cell) in line.iter().enumerate().take(to + 1).skip(from) {
            let color = if overlay.focused && cursor == Some(col) {
                self.chrome.background
            } else {
                cell.fg
            };
            self.paint_character(canvas, cell, col, row, color);
        }
        area
    }

    fn paint_buttons(&mut self, canvas: &mut Canvas, width: u32, overlay: Overlay) -> Rect {
        let left = self.dot_center(Button::Minimize, width).0 - DOT_RADIUS * self.scale;
        let area = Rect::new(
            left as i32 - 1,
            0,
            width as i32 - left as i32 + 1,
            self.scaled(PADDING_TOP),
        );
        canvas.set_clip(area);
        canvas.fill(area, self.chrome.background);
        for button in BUTTONS {
            let color = if overlay.hovered == Some(button) {
                match button {
                    Button::Minimize => self.chrome.minimize,
                    Button::Maximize => self.chrome.maximize,
                    Button::Close => self.chrome.close,
                }
            } else {
                self.chrome.dot
            };
            let (x, y) = self.dot_center(button, width);
            canvas.circle(x, y, DOT_RADIUS * self.scale, color);
        }
        area
    }

    /// A thin mark on the right edge showing the position in the history.
    fn paint_scroll_marker(
        &mut self,
        canvas: &mut Canvas,
        screen: &Screen,
        width: u32,
        visible: bool,
    ) -> Rect {
        let top = self.scaled(PADDING_TOP);
        let track = screen.rows as i32 * self.cell_height;
        let bar = self.scaled(3.0).max(1);
        let area = Rect::new(width as i32 - 2 * bar, top, bar, track);
        canvas.set_clip(area);
        canvas.fill(area, self.chrome.background);
        if visible && screen.history > 0 {
            let total = (screen.history + screen.rows) as i32;
            let length = (track * screen.rows as i32 / total).max(self.scaled(12.0));
            let before = (screen.history - screen.scrolled.min(screen.history)) as i32;
            let offset = (track - length) * before / screen.history as i32;
            // 40% opacity.
            let color = mix(self.chrome.scroll_marker, self.chrome.background, 102);
            canvas.fill(Rect::new(area.x, top + offset, bar, length), color);
        }
        area
    }

    /// Updates `pixels` to show `screen`. Pushes the areas that changed into `damage`.
    ///
    /// Pass `keep = false` when `pixels` does not hold the previous frame.
    pub fn paint(
        &mut self,
        pixels: &mut [u32],
        (width, height): (u32, u32),
        screen: &Screen,
        overlay: Overlay,
        keep: bool,
        damage: &mut Vec<Rect>,
    ) {
        damage.clear();
        if screen.cols == 0 || screen.rows == 0 {
            return;
        }
        let full = !keep
            || self.shown.len() != screen.cells.len()
            || self.shown_cols != screen.cols
            || self.shown_size != (width, height);
        let mut canvas = Canvas::new(pixels, width, height);
        let focus_changed = self.shown_overlay.focused != overlay.focused;

        if full {
            let bounds = canvas.bounds();
            canvas.fill(bounds, self.chrome.background);
            damage.push(bounds);
        }

        for row in 0..screen.rows {
            let start = row * screen.cols;
            let line = &screen.cells[start..start + screen.cols];
            let (mut first, mut last) = (screen.cols, 0);
            if full {
                (first, last) = (0, screen.cols - 1);
            } else {
                for (col, cell) in line.iter().enumerate() {
                    if self.shown[start + col] != *cell {
                        first = first.min(col);
                        last = last.max(col);
                    }
                }
                // The cursor leaving, arriving or changing shape.
                let cursor_changed = self.shown_cursor != screen.cursor || focus_changed;
                if cursor_changed {
                    for (col, _) in [self.shown_cursor, screen.cursor]
                        .into_iter()
                        .flatten()
                        .filter(|(_, cursor_row)| *cursor_row == row)
                    {
                        let col = col.min(screen.cols - 1);
                        first = first.min(col);
                        last = last.max((col + 1).min(screen.cols - 1));
                    }
                }
            }
            if first <= last {
                // Include the neighbors, where spilled pixels may remain.
                let first = first.saturating_sub(1);
                let last = (last + 1).min(screen.cols - 1);
                let area = self.paint_span(&mut canvas, screen, overlay, row, first, last);
                if !full {
                    damage.push(area);
                }
            }
        }

        let buttons = full
            || self.shown_overlay.hovered != overlay.hovered
            || self.shown_overlay.border != overlay.border;
        if buttons {
            let area = self.paint_buttons(&mut canvas, width, overlay);
            if !full {
                damage.push(area);
            }
        }
        // The buttons are painted over the corner, so the border always goes after them.
        if buttons {
            let bounds = canvas.bounds();
            let color = overlay.border.unwrap_or(self.chrome.background);
            let t = self.scaled(1.0).max(1);
            canvas.set_clip(bounds);
            for edge in [
                Rect::new(0, 0, bounds.width, t),
                Rect::new(0, bounds.height - t, bounds.width, t),
                Rect::new(0, 0, t, bounds.height),
                Rect::new(bounds.width - t, 0, t, bounds.height),
            ] {
                canvas.fill(edge, color);
                if !full {
                    damage.push(edge);
                }
            }
        }
        let position = (screen.scrolled, screen.history);
        if full
            || self.shown_overlay.scroll_marker != overlay.scroll_marker
            || (overlay.scroll_marker && self.shown_scroll != position)
        {
            let area = self.paint_scroll_marker(&mut canvas, screen, width, overlay.scroll_marker);
            if !full {
                damage.push(area);
            }
        }

        self.shown.clone_from(&screen.cells);
        self.shown_cols = screen.cols;
        self.shown_size = (width, height);
        self.shown_cursor = screen.cursor;
        self.shown_overlay = overlay;
        self.shown_scroll = position;
    }
}
