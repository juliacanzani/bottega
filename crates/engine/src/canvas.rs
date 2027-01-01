//! The state every step reads and changes.

use kurbo::Rect;
use rayon::prelude::*;

use crate::config::{Medium, Surface};
use crate::optics::{Band, Optics};
use crate::support::weave;

/// Films of paint in a cell that keep their pigments: the newest, and those of
/// the marks before it. Older ones are known only by their height and color.
const FILMS: usize = 3;

/// Thickest film that joins the one beside it when a cell runs out of room for
/// films, in meters. By eye: thin enough that the picture hardly changes.
const THIN: f32 = 1.5e-5;

/// The picture's surface as a grid of cells, row by row from the top left.
///
/// Each cell holds the films of the last few marks over whatever is beneath
/// them.
pub struct Canvas {
    pub columns: usize,
    pub rows: usize,
    /// Side of a cell, in meters.
    pub cell: f64,
    /// Height of the bare support, in meters.
    pub support: Vec<f32>,
    /// Thickness of the paint beneath the newest film, in meters.
    pub under: Vec<f32>,
    /// Color of everything beneath the films.
    backing: Vec<Band>,
    /// Thickness of each pigment in meters, film by film from the newest, cell
    /// by cell.
    films: Vec<f32>,
    /// When each film was laid, in seconds on the paint clock, in that order.
    laid_at: Vec<f32>,
    /// What decides how paint dries, if it does.
    drying: Option<Medium>,
    /// K and S of each pigment, per meter.
    optics: Vec<Optics>,
    /// The mark that laid each cell's newest film, counting from 1.
    laid_by: Vec<u32>,
    /// How far each cell stood above its surroundings when the present mark
    /// began, in meters. Only known where that mark can reach.
    relief: Vec<f32>,
    /// What the newest film's thickness would be had the mark met a level surface.
    even: Vec<f32>,
}

impl Canvas {
    pub(crate) fn new(
        (columns, rows): (usize, usize),
        cell: f64,
        surface: &Surface,
        drying: Option<Medium>,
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
            films: Vec::new(),
            laid_at: vec![0.0; cells * FILMS],
            drying,
            optics: Vec::new(),
            laid_by: vec![0; cells],
            relief: vec![0.0; cells],
            even: vec![0.0; cells],
        }
    }

    /// Makes room for one more pigment.
    pub(crate) fn add_pigment(&mut self, optics: Optics) {
        let before = self.optics.len();
        self.optics.push(optics);
        let after = self.optics.len();
        let films = self.columns * self.rows * FILMS;
        self.films.resize(films * after, 0.0);
        // Spread out in place, from the end, since a copy would double the
        // memory.
        for film in (0..films).rev() {
            self.films
                .copy_within(film * before..(film + 1) * before, film * after);
            self.films[film * after + before] = 0.0;
        }
    }

    /// Adds paint to a cell's newest film, in meters of one pigment.
    pub(crate) fn lay(&mut self, index: usize, pigment: usize, thickness: f32) {
        self.films[index * FILMS * self.optics.len() + pigment] += thickness;
    }

    /// Starts a film for a mark over what a cell holds, if it has none yet.
    /// One that stirs goes on with the newest film as long as that is wet.
    pub(crate) fn open(&mut self, index: usize, mark: u32, now: f32, stirs: bool) {
        if self.laid_by[index] == mark {
            return;
        }
        self.laid_by[index] = mark;
        let thickness = self.film_thickness(index);
        if stirs && thickness > 0.0 && self.wetness_of(index, 0, thickness, now) > 0.0 {
            self.even[index] = thickness;
            return;
        }
        self.even[index] = 0.0;
        if thickness > 0.0 {
            self.under[index] += thickness;
            let room = self.make_room(index, now);
            let pigments = self.optics.len();
            let cell = &mut self.films[index * FILMS * pigments..][..FILMS * pigments];
            cell.copy_within(..room * pigments, pigments);
            cell[..pigments].fill(0.0);
            self.laid_at[index * FILMS..][..=room].copy_within(..room, 1);
        }
        self.laid_at[index * FILMS] = now;
    }

    /// Empties one of a cell's films and returns which, by what changes least:
    /// one that is empty already, a thin wet one joined to a wet neighbor, or
    /// the oldest, which then counts as set.
    fn make_room(&mut self, index: usize, now: f32) -> usize {
        let thick: [f32; FILMS] = std::array::from_fn(|film| self.film(index, film).iter().sum());
        if let Some(empty) = thick.iter().position(|&t| t <= 0.0) {
            return empty;
        }
        let pigments = self.optics.len();
        let wet = |film: usize| self.wetness_of(index, film, thick[film], now) >= 1.0;
        let pair = (1..FILMS)
            .filter(|&film| wet(film - 1) && wet(film))
            .map(|film| (thick[film - 1].min(thick[film]), film))
            .filter(|&(thin, _)| thin <= THIN)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let room = pair.map_or(FILMS - 1, |(_, film)| film);
        if pair.is_some() {
            let [upper, lower] = [room - 1, room].map(|film| (index * FILMS + film) * pigments);
            for pigment in 0..pigments {
                self.films[upper + pigment] += self.films[lower + pigment];
            }
            let times = &mut self.laid_at[index * FILMS..][..FILMS];
            times[room - 1] = (times[room - 1] * thick[room - 1] + times[room] * thick[room])
                / (thick[room - 1] + thick[room]);
        } else {
            self.backing[index] = self.optics_of(index, room).over(self.backing[index]);
        }
        room
    }

    /// Lifts up to `most` meters of wet paint from beneath the newest film, from
    /// the top down, and calls `into` with each pigment and its thickness.
    pub(crate) fn lift(
        &mut self,
        index: usize,
        most: f32,
        now: f32,
        mut into: impl FnMut(usize, f32),
    ) {
        let pigments = self.optics.len();
        let mut left = most;
        for film in 1..FILMS {
            let thickness: f32 = self.film(index, film).iter().sum();
            if thickness <= 0.0 {
                continue;
            }
            let wet = self.wetness_of(index, film, thickness, now);
            let share = (left * wet / thickness).min(1.0);
            let start = (index * FILMS + film) * pigments;
            for (pigment, held) in self.films[start..start + pigments].iter_mut().enumerate() {
                if *held > 0.0 {
                    let taken = *held * share;
                    *held -= taken;
                    into(pigment, taken);
                }
            }
            left -= thickness * share;
            // Paint that stays shields what is beneath it.
            if share < 1.0 {
                break;
            }
        }
        let lifted = most - left;
        self.under[index] = (self.under[index] - lifted).max(0.0);
    }

    /// Takes a share of all the wet paint down to the first dry film, and calls
    /// `into` with each pigment and its thickness.
    pub(crate) fn stir(
        &mut self,
        index: usize,
        share: f32,
        now: f32,
        mut into: impl FnMut(usize, f32),
    ) {
        let pigments = self.optics.len();
        for film in 0..FILMS {
            let thickness: f32 = self.film(index, film).iter().sum();
            if thickness <= 0.0 {
                continue;
            }
            let share = share * self.wetness_of(index, film, thickness, now);
            if share <= 0.0 {
                break;
            }
            let start = (index * FILMS + film) * pigments;
            for (pigment, held) in self.films[start..start + pigments].iter_mut().enumerate() {
                let taken = *held * share;
                *held -= taken;
                into(pigment, taken);
            }
            if film > 0 {
                self.under[index] = (self.under[index] - thickness * share).max(0.0);
            }
        }
    }

    fn wetness_of(&self, index: usize, film: usize, thickness: f32, now: f32) -> f32 {
        self.drying.as_ref().map_or(1.0, |medium| {
            medium.wetness(now - self.laid_at[index * FILMS + film], thickness)
        })
    }

    /// How wet the topmost paint of a cell is at a time on the paint clock, from
    /// 1 to 0, or none if there is no paint.
    pub fn wetness(&self, index: usize, now: f64) -> Option<f32> {
        if self.thickness(index) <= 0.0 {
            return None;
        }
        let top = (0..FILMS).find_map(|film| {
            let thickness: f32 = self.film(index, film).iter().sum();
            (thickness > 0.0).then(|| self.wetness_of(index, film, thickness, now as f32))
        });
        Some(top.unwrap_or(0.0))
    }

    /// Thickness of each pigment in one film of a cell, the newest being 0.
    fn film(&self, index: usize, film: usize) -> &[f32] {
        let pigments = self.optics.len();
        &self.films[(index * FILMS + film) * pigments..][..pigments]
    }

    fn optics_of(&self, index: usize, film: usize) -> Optics {
        let mut sum = Optics::default();
        for (&thickness, optics) in self.film(index, film).iter().zip(&self.optics) {
            sum.add(optics, thickness);
        }
        sum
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
    pub(crate) fn standing(&self, index: usize) -> f32 {
        self.relief[index] + self.film_thickness(index) - self.even[index]
    }

    /// Notes what the present mark would have laid on a level surface.
    pub(crate) fn note_even(&mut self, index: usize, thickness: f32) {
        self.even[index] += thickness;
    }

    fn film_thickness(&self, index: usize) -> f32 {
        self.film(index, 0).iter().sum()
    }

    /// Thickness of all paint on a cell, in meters.
    pub fn thickness(&self, index: usize) -> f32 {
        self.under[index] + self.film_thickness(index)
    }

    /// Linear reflectance of a cell, before lighting.
    pub fn color(&self, index: usize) -> Band {
        (0..FILMS).rev().fold(self.backing[index], |beneath, film| {
            self.optics_of(index, film).over(beneath)
        })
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
