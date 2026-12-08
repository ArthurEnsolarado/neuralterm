//! The spinning ASCII donut, after Andy Sloane's famous `donut.c`.
//!
//! A torus is rotated in 3D, projected onto a small grid of characters and lit
//! from above: brighter spots get denser symbols.

/// From the faintest to the brightest.
const RAMP: [char; 10] = ['.', ',', ':', ';', '+', '*', '&', '#', '$', '@'];

/// Radius of the tube and of the ring, and the distance from the eye.
const TUBE: f32 = 1.0;
const RING: f32 = 2.0;
const DISTANCE: f32 = 5.0;
/// Points sampled around the tube and around the ring, for frames up to
/// `SMALL_ROWS` high. Bigger ones take more, so they have no holes; no more than
/// needed, since each point costs CPU.
const TUBE_STEPS: usize = 30;
const RING_STEPS: usize = 80;
const SMALL_ROWS: usize = 12;

pub struct Donut {
    cols: usize,
    rows: usize,
    cells: Vec<char>,
    depth: Vec<f32>,
    /// Sine and cosine of every sampled angle, computed once.
    tube_angles: Vec<(f32, f32)>,
    ring_angles: Vec<(f32, f32)>,
}

fn angles(steps: usize) -> Vec<(f32, f32)> {
    (0..steps)
        .map(|step| (step as f32 / steps as f32 * std::f32::consts::TAU).sin_cos())
        .collect()
}

impl Donut {
    pub fn new(cols: usize, rows: usize) -> Self {
        // The nearest side of the torus is magnified the most: it sets the count.
        let (tube, ring) = if rows <= SMALL_ROWS {
            (TUBE_STEPS, RING_STEPS)
        } else {
            (rows * 9 / 2, cols * 13 / 2)
        };
        Self::sampled(cols, rows, tube, ring)
    }

    fn sampled(cols: usize, rows: usize, tube: usize, ring: usize) -> Self {
        Self {
            cols,
            rows,
            cells: vec![' '; cols * rows],
            depth: vec![0.0; cols * rows],
            tube_angles: angles(tube),
            ring_angles: angles(ring),
        }
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    /// `cols * rows` characters, row by row. A space means nothing there.
    pub fn cells(&self) -> &[char] {
        &self.cells
    }

    /// Draws the donut as it is `seconds` after it started turning.
    pub fn render(&mut self, seconds: f32) {
        self.cells.fill(' ');
        self.depth.fill(0.0);

        // Rotation around two axes, at speeds that do not line up.
        let (sin_a, cos_a) = (1.0 + seconds * 1.1).sin_cos();
        let (sin_b, cos_b) = (1.0 + seconds * 0.55).sin_cos();

        // Characters are about twice as tall as wide, hence the halved vertical scale.
        let scale_x = self.cols as f32 * DISTANCE * 0.42 / (TUBE + RING);
        let scale_y = self.rows as f32 * DISTANCE * 0.42 / (TUBE + RING);

        for &(sin_t, cos_t) in &self.tube_angles {
            for &(sin_p, cos_p) in &self.ring_angles {
                let ring = RING + TUBE * cos_t;
                let side = TUBE * sin_t;

                let x = ring * (cos_b * cos_p + sin_a * sin_b * sin_p) - side * cos_a * sin_b;
                let y = ring * (sin_b * cos_p - sin_a * cos_b * sin_p) + side * cos_a * cos_b;
                let z = DISTANCE + cos_a * ring * sin_p + side * sin_a;
                let near = 1.0 / z;

                let col = (self.cols as f32 / 2.0 + scale_x * near * x) as isize;
                let row = (self.rows as f32 / 2.0 - scale_y * near * y) as isize;
                if col < 0 || row < 0 || col >= self.cols as isize || row >= self.rows as isize {
                    continue;
                }
                let at = row as usize * self.cols + col as usize;
                if near <= self.depth[at] {
                    continue;
                }

                let light = cos_p * cos_t * sin_b - cos_a * cos_t * sin_p - sin_a * sin_t
                    + cos_b * (cos_a * sin_t - cos_t * sin_a * sin_p);
                self.depth[at] = near;
                // `light` goes up to the square root of two; the dark side stays faint.
                let level =
                    (light.max(0.0) / std::f32::consts::SQRT_2 * RAMP.len() as f32) as usize;
                self.cells[at] = RAMP[level.min(RAMP.len() - 1)];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(seconds: f32) -> Vec<char> {
        let mut donut = Donut::new(22, 11);
        donut.render(seconds);
        donut.cells().to_vec()
    }

    #[test]
    fn draws_a_ring_that_fits_the_frame() {
        let cells = picture(0.0);
        let drawn = cells.iter().filter(|c| **c != ' ').count();
        assert!(drawn > 40 && drawn < 200, "{drawn} cells drawn");
        // Nothing is cut off at the corners.
        assert_eq!(cells[0], ' ');
        assert_eq!(cells[21], ' ');
    }

    #[test]
    fn it_turns_with_time() {
        assert_ne!(picture(0.0), picture(0.05));
        assert_eq!(picture(1.0), picture(1.0));
    }

    #[test]
    fn a_big_one_has_no_holes() {
        let mut worst = 0;
        for step in 0..40 {
            let seconds = step as f32 * 0.4;
            let mut donut = Donut::new(80, 40);
            let mut solid = Donut::sampled(80, 40, 600, 1800);
            donut.render(seconds);
            solid.render(seconds);
            // A hole is a cell showing something far behind the surface that
            // should be there, while the cells around it show that surface. The
            // outline does not count: there the surface only grazes the cell.
            let (seen, real) = (&donut.depth, &solid.depth);
            let holes = (1..39)
                .flat_map(|row| (1..79).map(move |col| row * 80 + col))
                .filter(|&at| {
                    let near = real[at] * 0.9;
                    let around = [at - 1, at + 1, at - 80, at + 80];
                    seen[at] < near && around.iter().filter(|&&a| seen[a] >= near).count() >= 3
                })
                .count();
            worst = worst.max(holes);
        }
        assert!(worst <= 1, "{worst} holes in one picture");
    }

    #[test]
    fn an_empty_frame_does_not_panic() {
        Donut::new(0, 0).render(1.0);
        Donut::new(1, 1).render(1.0);
    }
}
