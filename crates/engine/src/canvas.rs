//! The state every step reads and changes.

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
            self.laid_by[index] = mark;
        }
        for &(pigment, thickness) in paint {
            self.film[pigment][index] += thickness;
        }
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
