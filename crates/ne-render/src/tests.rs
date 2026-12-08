//! These need a system font, and are skipped where there is none.

use super::*;

fn screen(cols: usize, rows: usize, text: &str) -> Screen {
    let blank = Cell {
        c: ' ',
        fg: 0x00ff_ffff,
        bg: Chrome::NEURAL_DARK.background,
        style: 0,
    };
    let mut cells = vec![blank; cols * rows];
    for (cell, c) in cells.iter_mut().zip(text.chars()) {
        cell.c = c;
    }
    Screen {
        cols,
        rows,
        cells,
        cursor: Some((0, rows - 1)),
        scrolled: 0,
        history: 0,
    }
}

struct Window {
    painter: Painter,
    pixels: Vec<u32>,
    size: (u32, u32),
    damage: Vec<Rect>,
}

impl Window {
    fn new() -> Option<Self> {
        let painter = Painter::new(1.0, Chrome::NEURAL_DARK).ok()?;
        let size = painter.window_size(20, 5);
        Some(Self {
            painter,
            pixels: vec![0; (size.0 * size.1) as usize],
            size,
            damage: Vec::new(),
        })
    }

    fn paint(&mut self, screen: &Screen, overlay: Overlay) {
        self.paint_with(screen, None, overlay);
    }

    fn paint_with(&mut self, screen: &Screen, layer: Option<Layer>, overlay: Overlay) {
        self.painter.paint(
            &mut self.pixels,
            self.size,
            Frame {
                screen,
                layer,
                overlay,
            },
            true,
            &mut self.damage,
        );
    }
}

#[test]
fn window_size_and_grid_size_agree() {
    let Some(window) = Window::new() else { return };
    assert_eq!(
        window.painter.grid_size(window.size.0, window.size.1),
        (20, 5)
    );
}

#[test]
fn an_unchanged_screen_damages_nothing() {
    let Some(mut window) = Window::new() else {
        return;
    };
    let screen = screen(20, 5, "hello");
    window.paint(&screen, Overlay::default());
    assert_eq!(window.damage.len(), 1, "the first frame is full");
    window.paint(&screen, Overlay::default());
    assert!(window.damage.is_empty());
}

#[test]
fn one_changed_cell_damages_a_small_area_of_one_row() {
    let Some(mut window) = Window::new() else {
        return;
    };
    window.paint(&screen(20, 5, "hello"), Overlay::default());
    window.paint(&screen(20, 5, "hellO"), Overlay::default());
    let (cell_width, cell_height) = window.painter.cell_size();
    assert_eq!(window.damage.len(), 1);
    assert_eq!(window.damage[0].height, i32::from(cell_height));
    assert!(window.damage[0].width <= 3 * i32::from(cell_width));
}

#[test]
fn partial_repaint_matches_a_full_one() {
    let (Some(mut partial), Some(mut full)) = (Window::new(), Window::new()) else {
        return;
    };
    let overlay = Overlay {
        focused: true,
        ..Overlay::default()
    };
    partial.paint(&screen(20, 5, "mmmmmmmm"), overlay);
    let mut next = screen(20, 5, "mm  ─┼mm and more text");
    next.cursor = Some((3, 2));
    partial.paint(&next, overlay);
    full.paint(&next, overlay);
    assert_eq!(partial.pixels, full.pixels);
}

#[test]
fn buttons_are_found_where_they_are_drawn() {
    let Some(window) = Window::new() else { return };
    let width = window.size.0;
    let at = |from_right: f64| {
        window
            .painter
            .button_at(f64::from(width) - from_right, 12.0, width)
    };
    assert_eq!(at(1.0), Some(Button::Close));
    assert_eq!(at(39.0), Some(Button::Maximize));
    assert_eq!(at(77.0), Some(Button::Minimize));
    assert_eq!(at(150.0), None);
}
#[test]
fn a_hovered_button_takes_its_color() {
    let Some(mut window) = Window::new() else {
        return;
    };
    let screen = screen(20, 5, "");
    // A corner of the close button, away from its symbol.
    let corner = (2 * window.size.0 + window.size.0 - 3) as usize;
    window.paint(&screen, Overlay::default());
    assert_eq!(window.pixels[corner], Chrome::NEURAL_DARK.background);
    let hovered = Overlay {
        hovered: Some(Button::Close),
        ..Overlay::default()
    };
    window.paint(&screen, hovered);
    assert_eq!(window.pixels[corner], Chrome::NEURAL_DARK.close);
    assert!(!window.damage.is_empty());
}

#[test]
fn zoom_changes_the_cell_size_and_comes_back() {
    let Some(mut window) = Window::new() else {
        return;
    };
    let normal = window.painter.cell_size();
    window.painter.zoom(4);
    assert!(window.painter.cell_size() > normal);
    window.painter.zoom(0);
    assert_eq!(window.painter.cell_size(), normal);
    window.painter.zoom(-100);
    assert!(window.painter.cell_size().0 >= 1);
}

#[test]
fn the_layer_changes_only_its_cells_and_leaves_no_trace() {
    let (Some(mut window), Some(mut clean)) = (Window::new(), Window::new()) else {
        return;
    };
    let screen = screen(20, 5, "hello");
    let cells = ['@'; 6];
    let layer = Layer {
        cols: 3,
        rows: 2,
        cells: &cells,
    };
    window.paint(&screen, Overlay::default());
    window.paint_with(&screen, Some(layer), Overlay::default());
    assert_eq!(window.damage.len(), 2, "two rows of the layer");
    window.paint(&screen, Overlay::default());
    clean.paint(&screen, Overlay::default());
    assert_eq!(window.pixels, clean.pixels);
}
