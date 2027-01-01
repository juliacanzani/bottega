//! The state every step reads and changes.

use kurbo::Rect;
use rayon::prelude::*;

use crate::config::Surface;
use crate::optics::{Band, Optics};
use crate::support::weave;

/// The picture's surface as a grid of cells, row by row from the top left.
///
/// Each cell holds one film of paint over whatever is beneath it. The film
/// keeps its pigments apart; what is beneath is known only by its height and
/// color.
pub struct Canvas {
    pub columns: usize,
    pub rows: usize,
    /// Side of a cell, in meters.
    pub cell: f64,
    /// Height of the bare support, in meters.
    pub support: Vec<f32>,
    /// Thickness of the paint beneath the film, in meters.
    pub under: Vec<f32>,
    /// Color of everything beneath the film.
    backing: Vec<Band>,
    /// Thickness of each pigment in the film, in meters.
    film: Vec<Vec<f32>>,
    /// K and S of each pigment, per meter.
    optics: Vec<Optics>,
    /// The mark that laid each cell's film, counting from 1.
    laid_by: Vec<u32>,
    /// How far each cell stood above its surroundings when the present mark
    /// began, in meters. Only known where that mark can reach.
    relief: Vec<f32>,
    /// What the film's thickness would be had the mark met a level surface.
    even: Vec<f32>,
}

impl Canvas {
    pub(crate) fn new(
        (columns, rows): (usize, usize),
        cell: f64,
        surface: &Surface,
        seed: u64,
    ) -> Self {
        let cells = columns * rows;
        Self {
            columns,
            rows,
            cell,
            support: weave(surface, seed, columns, rows, cell),
            under: vec![0.0; cells],
            backing: vec![surface.color.linear; cells],
            film: Vec::new(),
            optics: Vec::new(),
            laid_by: vec![0; cells],
            relief: vec![0.0; cells],
            even: vec![0.0; cells],
        }
    }

    /// Makes room for one more pigment.
    pub(crate) fn add_pigment(&mut self, optics: Optics) {
        self.film.push(vec![0.0; self.columns * self.rows]);
        self.optics.push(optics);
    }

    /// Lays paint on a cell, in meters of each pigment.
    ///
    /// Paint from an earlier mark counts as set: the new mark covers it and
    /// does not mix with it.
    pub(crate) fn lay(&mut self, index: usize, mark: u32, paint: &[(usize, f32)]) {
        if self.laid_by[index] != mark {
            self.backing[index] = self.color(index);
            self.under[index] += self.film_thickness(index);
            for plane in &mut self.film {
                plane[index] = 0.0;
            }
            self.even[index] = 0.0;
            self.laid_by[index] = mark;
        }
        for &(pigment, thickness) in paint {
            self.film[pigment][index] += thickness;
        }
    }

    /// Measures how far each cell within `bounds` stands above the mean of the
    /// cells within `reach` of it. Both are in meters.
    pub(crate) fn measure_relief(&mut self, bounds: Rect, reach: f64) {
        let block = |from: f64, to: f64, end: usize| {
            let cells = |v: f64| (v / self.cell).max(0.0) as usize;
            cells(from).min(end)..(cells(to) + 1).min(end)
        };
        let columns = block(bounds.x0, bounds.x1, self.columns);
        let rows = block(bounds.y0, bounds.y1, self.rows);
        if columns.is_empty() || rows.is_empty() {
            return;
        }
        let reach = (reach / self.cell).round() as usize;
        let near = |at: usize, end: usize| at.saturating_sub(reach)..(at + reach + 1).min(end);
        let outer = near(columns.start, self.columns).start..near(columns.end, self.columns).end;
        let canvas = &*self;
        // Running sums along each row, then down the rows.
        let sums: Vec<Vec<f64>> = (0..self.rows)
            .into_par_iter()
            .map(|row| {
                if row + reach < rows.start || row > rows.end + reach {
                    return Vec::new();
                }
                let mut sum = 0.0;
                std::iter::once(0.0)
                    .chain(outer.clone().map(|column| {
                        let index = row * canvas.columns + column;
                        sum += f64::from(canvas.support[index] + canvas.thickness(index));
                        sum
                    }))
                    .collect()
            })
            .collect();
        let relief: Vec<Vec<f32>> = rows
            .clone()
            .into_par_iter()
            .map(|row| {
                let around = near(row, canvas.rows);
                columns
                    .clone()
                    .map(|column| {
                        let across = near(column, canvas.columns);
                        let (from, to) = (across.start - outer.start, across.end - outer.start);
                        let total: f64 = around.clone().map(|r| sums[r][to] - sums[r][from]).sum();
                        let index = row * canvas.columns + column;
                        let height = canvas.support[index] + canvas.thickness(index);
                        height - (total / (around.len() * across.len()) as f64) as f32
                    })
                    .collect()
            })
            .collect();
        for (row, values) in rows.zip(relief) {
            let start = row * self.columns + columns.start;
            self.relief[start..start + values.len()].copy_from_slice(&values);
        }
    }

    /// How far a cell now stands above its surroundings, leaving out what the
    /// present mark's own grooves make of it, in meters.
    pub(crate) fn standing(&self, index: usize, mark: u32) -> f32 {
        if self.laid_by[index] == mark {
            self.relief[index] + self.film_thickness(index) - self.even[index]
        } else {
            self.relief[index]
        }
    }

    /// Notes what the present mark would have laid on a level surface.
    pub(crate) fn note_even(&mut self, index: usize, thickness: f32) {
        self.even[index] += thickness;
    }

    fn film_thickness(&self, index: usize) -> f32 {
        self.film.iter().map(|plane| plane[index]).sum()
    }

    /// Thickness of all paint on a cell, in meters.
    pub fn thickness(&self, index: usize) -> f32 {
        self.under[index] + self.film_thickness(index)
    }

    /// Linear reflectance of a cell, before lighting.
    pub fn color(&self, index: usize) -> Band {
        let mut film = Optics::default();
        for (plane, optics) in self.film.iter().zip(&self.optics) {
            film.add(optics, plane[index]);
        }
        film.over(self.backing[index])
    }

    /// Height of the surface and its color, per cell, for the renderer.
    pub(crate) fn surface(&self) -> Vec<[f32; 4]> {
        (0..self.columns * self.rows)
            .into_par_iter()
            .map(|index| {
                let [r, g, b] = self.color(index);
                [r, g, b, self.support[index] + self.thickness(index)]
            })
            .collect()
    }

    /// Volume of all paint on the canvas, in cubic meters.
    pub fn paint_volume(&self) -> f64 {
        let thickness: f64 = (0..self.columns * self.rows)
            .map(|index| f64::from(self.thickness(index)))
            .sum();
        thickness * self.cell * self.cell
    }
}
