//! The state every step reads and changes.

use kurbo::Rect;
use rayon::prelude::*;

use crate::config::{Film, Medium, Pigment, Surface};
use crate::graphite::{Layer, seen};
use crate::optics::{Band, Optics};
use crate::support::support;

/// Films of paint in a cell that keep their pigments: the newest, and those of
/// the marks before it. Older ones are known only by their height and color.
const FILMS: usize = 3;

/// Thickest film that joins the one beside it when a cell runs out of room for
/// films, in meters. By eye: thin enough that the picture hardly changes.
const THIN: f32 = 1.5e-5;

/// How deep a brush that stirs works the wet paint, in meters. By eye.
pub const WORKED: f32 = 4.0e-5;

/// How fast paint softens as liquid is added: what it bears goes with its share of
/// pigment to this power. Fitted to ultramarine in linseed oil at 18, 32 and 48% by
/// volume; other pigments measured lie between about 3 and 7.
pub(crate) const SOFTENS: f32 = 5.3;

/// Least of the paint that a mark goes on with worth setting apart as a film, in meters.
const SPLIT: f32 = 1.0e-6;

/// How a mark meets the wet paint of a cell.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Opens {
    /// It covers it with a film of its own.
    Covering,
    /// It drags paint over it, and blends in what was dragged there before.
    Dragging,
    /// It works the top of it.
    Stirring,
}

/// What is known of the paints on a canvas, whichever cell they are in.
struct Paints {
    /// What decides how paint dries, if it does.
    drying: Option<Medium>,
    /// K and S of each pigment, per meter.
    optics: Vec<Optics>,
    /// Natural logarithm of each pigment's yield stress in pascals. None for a liquid.
    stiffness: Vec<Option<f32>>,
}

impl Paints {
    /// How wet a film is, from 1 to 0.
    fn wetness(&self, laid_at: f32, thickness: f32, now: f32) -> f32 {
        self.drying
            .as_ref()
            .map_or(1.0, |medium| medium.wetness(now - laid_at, thickness))
    }

    fn optics_of(&self, film: &[f32]) -> Optics {
        let mut sum = Optics::default();
        for (&thickness, optics) in film.iter().zip(&self.optics) {
            sum.add(optics, thickness);
        }
        sum
    }

    /// Thickness of the wet paint on a cell that lies on nothing but wet paint or the
    /// ground, in meters, and the pull it can bear before it flows, in pascals. Paint
    /// bears more as it sets.
    fn can_move(&self, films: &[f32], laid_at: &[f32], now: f32) -> (f32, f32) {
        let (mut wet, mut bears) = (0.0, 0.0);
        for (pigments, &laid_at) in films.chunks_exact(self.optics.len().max(1)).zip(laid_at) {
            let thickness: f32 = pigments.iter().sum();
            if thickness <= 0.0 {
                continue;
            }
            let wetness = self.wetness(laid_at, thickness, now);
            if wetness <= 0.0 {
                break;
            }
            // Mixtures lie between their pigments, by ratio and not by difference.
            let (mut stiff, mut sum) = (0.0, 0.0);
            for (&part, log) in pigments.iter().zip(&self.stiffness) {
                if let Some(log) = log {
                    stiff += part;
                    sum += part * log;
                }
            }
            wet += thickness;
            if stiff > 0.0 {
                // Most paint is not thinned, and a power takes long to work out.
                let thinned = if stiff < thickness {
                    (stiff / thickness).powf(SOFTENS)
                } else {
                    1.0
                };
                bears += thickness * (sum / stiff).exp() * thinned / wetness;
            }
        }
        if wet > 0.0 {
            (wet, bears / wet)
        } else {
            (0.0, 0.0)
        }
    }
}

/// The picture's surface as a grid of cells, row by row from the top left.
///
/// Each cell holds the films of the last few marks over whatever is beneath
/// them.
pub struct Canvas {
    pub columns: usize,
    pub rows: usize,
    /// Side of a cell, in meters.
    pub cell: f64,
    /// Height of the bare support, in meters. A pencil presses it down.
    pub support: Vec<f32>,
    /// Its relief finer than a cell, as a standard deviation in meters.
    pub(crate) fine: f64,
    pub(crate) surface: Surface,
    /// Graphite on the support, or on paint that had dried, beneath the films. None
    /// until the first pencil mark.
    graphite: Option<Layer>,
    /// Thickness of the paint beneath the newest film, in meters.
    pub under: Vec<f32>,
    /// Color of everything beneath the films.
    backing: Vec<Band>,
    /// Thickness of each pigment in meters, film by film from the newest, cell
    /// by cell.
    films: Vec<f32>,
    /// When each film was laid, in seconds on the paint clock, in that order.
    laid_at: Vec<f32>,
    paints: Paints,
    /// Of the wet paint, in newtons per meter.
    surface_tension: f32,
    /// The mark that laid each cell's newest film, counting from 1.
    laid_by: Vec<u32>,
    /// Whether a brush without paint dragged each cell's newest film there.
    dragged: Vec<bool>,
    /// How far each cell stood above its surroundings when the present mark
    /// began, in meters. Only known where that mark can reach.
    relief: Vec<f32>,
    /// The height of those surroundings, in meters.
    around: Vec<f32>,
    /// What the newest film's thickness would be had the mark met a level surface.
    even: Vec<f32>,
}

impl Canvas {
    pub(crate) fn new(
        (columns, rows): (usize, usize),
        cell: f64,
        surface: &Surface,
        medium: &Medium,
        dries: bool,
        seed: u64,
    ) -> Self {
        let cells = columns * rows;
        let (support, fine) = support(surface, seed, columns, rows, cell);
        Self {
            columns,
            rows,
            cell,
            support,
            fine,
            surface: surface.clone(),
            graphite: None,
            under: vec![0.0; cells],
            backing: vec![surface.color.linear; cells],
            films: Vec::new(),
            laid_at: vec![0.0; cells * FILMS],
            paints: Paints {
                drying: dries.then(|| medium.clone()),
                optics: Vec::new(),
                stiffness: Vec::new(),
            },
            surface_tension: medium.surface_tension,
            laid_by: vec![0; cells],
            dragged: vec![false; cells],
            relief: vec![0.0; cells],
            around: vec![0.0; cells],
            even: vec![0.0; cells],
        }
    }

    /// Makes room for one more pigment.
    pub(crate) fn add_pigment(&mut self, pigment: &Pigment) {
        let before = self.paints.optics.len();
        self.paints.optics.push(pigment.optics());
        self.paints
            .stiffness
            .push((!pigment.is_liquid()).then(|| pigment.yield_stress.ln()));
        let after = self.paints.optics.len();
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

    /// All of it.
    pub(crate) fn whole(&mut self) -> Rows<'_> {
        let (covered, lead) = self
            .graphite
            .as_mut()
            .map(|layer| (&mut layer.covered[..], &layer.lead[..]))
            .unzip();
        Rows {
            columns: self.columns,
            first: 0,
            paints: &self.paints,
            under: &mut self.under,
            backing: &mut self.backing,
            films: &mut self.films,
            laid_at: &mut self.laid_at,
            laid_by: &mut self.laid_by,
            dragged: &mut self.dragged,
            relief: &mut self.relief,
            around: &self.around,
            even: &mut self.even,
            covered,
            lead,
        }
    }

    /// The same as for some of its rows.
    pub(crate) fn can_move(&self, index: usize, now: f32) -> (f32, f32) {
        let pigments = self.paints.optics.len();
        let films = &self.films[index * FILMS * pigments..][..FILMS * pigments];
        let laid_at = &self.laid_at[index * FILMS..][..FILMS];
        self.paints.can_move(films, laid_at, now)
    }

    /// Color of everything beneath the films, graphite included.
    fn beneath(&self, index: usize) -> Band {
        let bare = self.backing[index];
        match &self.graphite {
            Some(layer) => shaded(bare, layer.covered[index], layer.lead[index]),
            None => bare,
        }
    }

    fn wetness_of(&self, index: usize, film: usize, thickness: f32, now: f32) -> f32 {
        let laid_at = self.laid_at[index * FILMS + film];
        self.paints.wetness(laid_at, thickness, now)
    }

    /// Thickness of each pigment in one film of a cell, the newest being 0.
    fn film(&self, index: usize, film: usize) -> &[f32] {
        let pigments = self.paints.optics.len();
        &self.films[(index * FILMS + film) * pigments..][..pigments]
    }

    fn optics_of(&self, index: usize, film: usize) -> Optics {
        self.paints.optics_of(self.film(index, film))
    }

    fn film_thickness(&self, index: usize) -> f32 {
        self.film(index, 0).iter().sum()
    }

    /// The graphite on it, from the first pencil mark on.
    pub(crate) fn graphite(&mut self) -> &mut Layer {
        let cells = self.columns * self.rows;
        self.graphite
            .get_or_insert_with(|| Layer::new(cells, &self.surface, self.fine))
    }

    /// Share of a cell covered by graphite that paint has not buried.
    pub fn covered(&self, index: usize) -> f32 {
        self.graphite.as_ref().map_or(0.0, |l| l.covered[index])
    }

    /// How far a cell has been pressed down for good, in meters.
    pub fn dented(&self, index: usize) -> f32 {
        self.graphite.as_ref().map_or(0.0, |l| l.dented[index])
    }

    /// Readies a cell for graphite, which goes over all paint there is. Returns whether
    /// it holds: not on paint that is still wet.
    pub(crate) fn close(&mut self, index: usize, now: f32) -> bool {
        for film in 0..FILMS {
            let thickness: f32 = self.film(index, film).iter().sum();
            if thickness > 0.0 && self.wetness_of(index, film, thickness, now) > 0.0 {
                return false;
            }
        }
        for film in (0..FILMS).rev() {
            let thickness: f32 = self.film(index, film).iter().sum();
            if thickness <= 0.0 {
                continue;
            }
            self.whole().sink(index, film);
            if film == 0 {
                self.under[index] += thickness;
            }
            let pigments = self.paints.optics.len();
            self.films[(index * FILMS + film) * pigments..][..pigments].fill(0.0);
        }
        true
    }

    /// Adds paint that flowed here to the topmost film there is.
    pub(crate) fn settle_on(&mut self, index: usize, pigment: usize, thickness: f32) {
        let film = (0..FILMS)
            .find(|&film| self.film(index, film).iter().any(|&t| t > 0.0))
            .unwrap_or(0);
        self.films[(index * FILMS + film) * self.paints.optics.len() + pigment] += thickness;
        if film > 0 {
            self.under[index] += thickness;
        }
    }

    pub(crate) fn laid_by(&self, index: usize) -> u32 {
        self.laid_by[index]
    }

    pub(crate) fn pigments(&self) -> usize {
        self.paints.optics.len()
    }

    pub(crate) fn surface_tension(&self) -> f32 {
        self.surface_tension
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
        let measured: Vec<Vec<(f32, f32)>> = rows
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
                        let mean = (total / (around.len() * across.len()) as f64) as f32;
                        (height - mean, mean)
                    })
                    .collect()
            })
            .collect();
        for (row, values) in rows.zip(measured) {
            let start = row * self.columns + columns.start;
            for (index, (relief, mean)) in (start..).zip(values) {
                self.relief[index] = relief;
                self.around[index] = mean;
            }
        }
    }

    /// Thickness of all paint on a cell, in meters.
    pub fn thickness(&self, index: usize) -> f32 {
        self.under[index] + self.film_thickness(index)
    }

    /// Linear reflectance of a cell, before lighting.
    pub fn color(&self, index: usize) -> Band {
        (0..FILMS).rev().fold(self.beneath(index), |beneath, film| {
            self.optics_of(index, film).over(beneath)
        })
    }

    /// The paint of a cell that a brush can stir up at a time on the paint clock, all of it
    /// mixed, its thickness in meters, and the color of everything else there.
    pub fn loose(&self, index: usize, now: f64) -> (Film, f32, Band) {
        let (mut loose, mut thick) = (Film::default(), 0.0);
        let mut left = WORKED;
        let mut stays = [1.0; FILMS];
        for (film, stays) in stays.iter_mut().enumerate() {
            let held: f32 = self.film(index, film).iter().sum();
            if held <= 0.0 {
                continue;
            }
            // As when a mark opens a film: a sliver beneath stays with what is above it.
            let whole = film == 0 && held - left <= SPLIT;
            let reached = if whole { 1.0 } else { (left / held).min(1.0) };
            let share = reached * self.wetness_of(index, film, held, now as f32);
            if share <= 0.0 {
                break;
            }
            loose.0.add(&self.optics_of(index, film), share);
            thick += held * share;
            *stays = 1.0 - share;
            left -= held;
            if left <= 0.0 {
                break;
            }
        }
        let beneath = (0..FILMS).rev().fold(self.beneath(index), |beneath, film| {
            let mut rest = Optics::default();
            rest.add(&self.optics_of(index, film), stays[film]);
            rest.over(beneath)
        });
        (loose, thick, beneath)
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

    /// For the renderer: how much of each cell mirrors light as graphite, the share of
    /// light that this lead mirrors, and how much mirrors as the medium. The last is spare.
    /// A single entry if all of it mirrors as the medium does.
    pub(crate) fn finish(&self) -> Vec<[f32; 4]> {
        if self.graphite.is_none() && !self.surface.matte {
            return vec![[0.0, 0.0, 1.0, 0.0]];
        }
        (0..self.columns * self.rows)
            .into_par_iter()
            .map(|index| {
                let buried = (0..FILMS).any(|film| self.film(index, film).iter().any(|&t| t > 0.0));
                let graphite = if buried { 0.0 } else { self.covered(index) };
                let bare = self.surface.matte && self.thickness(index) <= 0.0;
                let mirrors = self.graphite.as_ref().map_or(0.0, |l| l.lead[index][3]);
                let medium = if bare { 0.0 } else { 1.0 - graphite };
                [graphite, mirrors, medium, 0.0]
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

/// Whole rows of the canvas, held apart from the rest so that several can be worked on
/// at once. Cells are counted from the first of them.
pub(crate) struct Rows<'a> {
    columns: usize,
    /// The first of their cells, as the canvas counts.
    first: usize,
    paints: &'a Paints,
    under: &'a mut [f32],
    backing: &'a mut [Band],
    films: &'a mut [f32],
    laid_at: &'a mut [f32],
    laid_by: &'a mut [u32],
    dragged: &'a mut [bool],
    relief: &'a mut [f32],
    around: &'a [f32],
    even: &'a mut [f32],
    /// Share of each cell covered by graphite, once there is any.
    covered: Option<&'a mut [f32]>,
    /// The lead that lies there, as the canvas has it.
    lead: Option<&'a [[f32; 4]]>,
}

impl<'a> Rows<'a> {
    /// The cell at a place on the canvas, if it is one of these.
    pub(crate) fn at(&self, column: i64, row: i64) -> Option<usize> {
        let columns = self.columns as i64;
        if column < 0 || row < 0 || column >= columns {
            return None;
        }
        let index = (row * columns + column) as usize;
        index
            .checked_sub(self.first)
            .filter(|&index| index < self.under.len())
    }

    /// Parts them before a row of the canvas.
    pub(crate) fn split(self, row: i64) -> (Self, Self) {
        let cells = (row.max(0) as usize * self.columns).saturating_sub(self.first);
        let cells = cells.min(self.under.len());
        let films = cells * FILMS;
        let under = self.under.split_at_mut(cells);
        let backing = self.backing.split_at_mut(cells);
        let pigments = self.paints.optics.len();
        let thick = self.films.split_at_mut(films * pigments);
        let laid_at = self.laid_at.split_at_mut(films);
        let laid_by = self.laid_by.split_at_mut(cells);
        let dragged = self.dragged.split_at_mut(cells);
        let relief = self.relief.split_at_mut(cells);
        let around = self.around.split_at(cells);
        let even = self.even.split_at_mut(cells);
        let covered = self
            .covered
            .map(|covered| covered.split_at_mut(cells))
            .unzip();
        let lead = self.lead.map(|lead| lead.split_at(cells)).unzip();
        let (columns, first, paints) = (self.columns, self.first, self.paints);
        (
            Self {
                columns,
                first,
                paints,
                under: under.0,
                backing: backing.0,
                films: thick.0,
                laid_at: laid_at.0,
                laid_by: laid_by.0,
                dragged: dragged.0,
                relief: relief.0,
                around: around.0,
                even: even.0,
                covered: covered.0,
                lead: lead.0,
            },
            Self {
                columns,
                first: first + cells,
                paints,
                under: under.1,
                backing: backing.1,
                films: thick.1,
                laid_at: laid_at.1,
                laid_by: laid_by.1,
                dragged: dragged.1,
                relief: relief.1,
                around: around.1,
                even: even.1,
                covered: covered.1,
                lead: lead.1,
            },
        )
    }

    /// Adds paint to a cell's newest film, in meters of one pigment.
    pub(crate) fn lay(&mut self, index: usize, pigment: usize, thickness: f32) {
        self.films[index * FILMS * self.paints.optics.len() + pigment] += thickness;
    }

    /// Starts a film for a mark over what a cell holds, if it has none yet.
    pub(crate) fn open(&mut self, index: usize, mark: u32, now: f32, how: Opens) {
        if self.laid_by[index] == mark {
            return;
        }
        self.laid_by[index] = mark;
        let thickness = self.film_thickness(index);
        let wet = thickness > 0.0 && self.wetness_of(index, 0, thickness, now) > 0.0;
        // How much of the newest film it goes on with.
        let top = match how {
            _ if !wet => 0.0,
            Opens::Covering => 0.0,
            Opens::Dragging if self.dragged[index] => thickness,
            Opens::Dragging => 0.0,
            Opens::Stirring => thickness.min(WORKED),
        };
        self.dragged[index] = how == Opens::Dragging;
        // However thin, paint that the mark does not go on with keeps its own age.
        if thickness > 0.0 && (top <= 0.0 || thickness - top > SPLIT) {
            // What lies deeper stays as it is, in a film of its own.
            let laid = self.laid_at[index * FILMS];
            self.cover(index, now);
            if top > 0.0 {
                let pigments = self.paints.optics.len();
                let start = index * FILMS * pigments;
                let (new, rest) = self.films[start..start + 2 * pigments].split_at_mut(pigments);
                for (new, rest) in new.iter_mut().zip(rest) {
                    *new = *rest * top / thickness;
                    *rest -= *new;
                }
                self.under[index] -= top;
                self.laid_at[index * FILMS] = laid;
            }
        }
        self.even[index] = self.film_thickness(index);
        if self.even[index] > 0.0 {
            return;
        }
        self.laid_at[index * FILMS] = now;
    }

    /// Starts an empty film over those that a cell holds.
    fn cover(&mut self, index: usize, now: f32) {
        self.under[index] += self.film_thickness(index);
        let room = self.make_room(index, now);
        let pigments = self.paints.optics.len();
        let cell = &mut self.films[index * FILMS * pigments..][..FILMS * pigments];
        cell.copy_within(..room * pigments, pigments);
        cell[..pigments].fill(0.0);
        self.laid_at[index * FILMS..][..=room].copy_within(..room, 1);
    }

    /// Empties one of a cell's films and returns which, by what changes least:
    /// one that is empty already, a thin wet one joined to a wet neighbor, or
    /// the oldest, which then counts as set.
    fn make_room(&mut self, index: usize, now: f32) -> usize {
        let thick: [f32; FILMS] = std::array::from_fn(|film| self.film(index, film).iter().sum());
        if let Some(empty) = thick.iter().position(|&t| t <= 0.0) {
            return empty;
        }
        let pigments = self.paints.optics.len();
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
            self.sink(index, room);
        }
        room
    }

    /// Makes a film part of the color beneath the films.
    fn sink(&mut self, index: usize, film: usize) {
        let covered = self.covered.as_deref().map_or(0.0, |c| c[index]);
        let lead = self.lead.map_or([0.0; 4], |l| l[index]);
        let beneath = shaded(self.backing[index], covered, lead);
        self.backing[index] = self.paints.optics_of(self.film(index, film)).over(beneath);
        if let Some(covered) = &mut self.covered {
            covered[index] = 0.0;
        }
    }

    /// Lifts up to `most` meters of wet paint from the top down, from `beneath` the
    /// newest film or from that too, and calls `into` with each pigment and its
    /// thickness.
    pub(crate) fn lift(
        &mut self,
        index: usize,
        most: f32,
        beneath: bool,
        now: f32,
        mut into: impl FnMut(usize, f32),
    ) {
        if most <= 0.0 {
            return;
        }
        let pigments = self.paints.optics.len();
        let mut left = most;
        for film in usize::from(beneath)..FILMS {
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
            if film == 0 {
                self.even[index] -= thickness * share;
            } else {
                self.under[index] = (self.under[index] - thickness * share).max(0.0);
            }
            // Paint that stays shields what is beneath it.
            if share < 1.0 {
                break;
            }
        }
    }

    /// Takes a share of the topmost wet paint, as deep as a brush that stirs works it,
    /// and calls `into` with each pigment and its thickness.
    pub(crate) fn stir(
        &mut self,
        index: usize,
        share: f32,
        now: f32,
        mut into: impl FnMut(usize, f32),
    ) {
        let pigments = self.paints.optics.len();
        let mut left = WORKED;
        for film in 0..FILMS {
            let thickness: f32 = self.film(index, film).iter().sum();
            if thickness <= 0.0 {
                continue;
            }
            // The newest film is what it works, even where paint has gathered on it.
            let reached = if film == 0 {
                1.0
            } else {
                (left / thickness).min(1.0)
            };
            let share = share * reached * self.wetness_of(index, film, thickness, now);
            if share <= 0.0 {
                break;
            }
            let start = (index * FILMS + film) * pigments;
            for (pigment, held) in self.films[start..start + pigments].iter_mut().enumerate() {
                let taken = *held * share;
                *held -= taken;
                into(pigment, taken);
            }
            if film == 0 {
                self.even[index] -= thickness * share;
            } else {
                self.under[index] = (self.under[index] - thickness * share).max(0.0);
            }
            left -= thickness;
            if left <= 0.0 {
                break;
            }
        }
    }

    /// Takes up to `most` meters off a cell that stands too high, from the top
    /// down, and calls `into` with each pigment and its thickness. The hairs leave
    /// `left` meters beneath them.
    pub(crate) fn scrape(
        &mut self,
        index: usize,
        most: f32,
        left: f32,
        now: f32,
        into: impl FnMut(usize, f32),
    ) {
        let held: f32 = (0..FILMS).flat_map(|film| self.film(index, film)).sum();
        let (under, even) = (self.under[index], self.even[index]);
        self.lift(index, most.min(held - left), false, now, into);
        // This does lower the cell.
        self.even[index] = even;
        self.relief[index] -= under - self.under[index];
    }

    /// Thickness of the wet paint on a cell that lies on nothing but wet paint or the
    /// ground, in meters, and the pull it can bear before it flows, in pascals.
    pub(crate) fn can_move(&self, index: usize, now: f32) -> (f32, f32) {
        let pigments = self.paints.optics.len();
        let films = &self.films[index * FILMS * pigments..][..FILMS * pigments];
        let laid_at = &self.laid_at[index * FILMS..][..FILMS];
        self.paints.can_move(films, laid_at, now)
    }

    /// Takes wet paint off the top of a cell as it flows away, and calls `into` with
    /// each pigment and its thickness.
    pub(crate) fn drain(
        &mut self,
        index: usize,
        most: f32,
        now: f32,
        mut into: impl FnMut(usize, f32),
    ) {
        let pigments = self.paints.optics.len();
        let mut left = most;
        for film in 0..FILMS {
            let thickness = self.film(index, film).iter().sum::<f32>();
            if thickness <= 0.0 {
                continue;
            }
            if left <= 0.0 || self.wetness_of(index, film, thickness, now) <= 0.0 {
                break;
            }
            let share = (left / thickness).min(1.0);
            let start = (index * FILMS + film) * pigments;
            for (pigment, held) in self.films[start..start + pigments].iter_mut().enumerate() {
                let taken = *held * share;
                *held -= taken;
                into(pigment, taken);
            }
            left -= thickness * share;
            if film > 0 {
                self.under[index] = (self.under[index] - thickness * share).max(0.0);
            }
        }
    }

    /// How far a cell now stands above its surroundings, leaving out what the
    /// present mark's own grooves make of it, in meters.
    pub(crate) fn standing(&self, index: usize) -> f32 {
        self.relief[index] + self.film_thickness(index) - self.even[index]
    }

    /// Height of a cell's surroundings when the present mark began, in meters.
    pub(crate) fn around(&self, index: usize) -> f32 {
        self.around[index]
    }

    /// Notes what the present mark would have laid on a level surface.
    pub(crate) fn note_even(&mut self, index: usize, thickness: f32) {
        self.even[index] += thickness;
    }

    fn wetness_of(&self, index: usize, film: usize, thickness: f32, now: f32) -> f32 {
        let laid_at = self.laid_at[index * FILMS + film];
        self.paints.wetness(laid_at, thickness, now)
    }

    /// Thickness of each pigment in one film of a cell, the newest being 0.
    fn film(&self, index: usize, film: usize) -> &[f32] {
        let pigments = self.paints.optics.len();
        &self.films[(index * FILMS + film) * pigments..][..pigments]
    }

    fn film_thickness(&self, index: usize) -> f32 {
        self.film(index, 0).iter().sum()
    }
}

/// Color of what lies beneath the films where graphite covers a share of it.
fn shaded(bare: Band, covered: f32, [r, g, b, _]: [f32; 4]) -> Band {
    if covered > 0.0 {
        seen(covered, [r, g, b], bare)
    } else {
        bare
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Kind, Library};

    #[test]
    fn paint_laid_on_a_dry_trace_is_fresh() {
        let mut library = Library::default();
        let add = |library: &mut Library, kind, name, text| library.add(kind, name, text).unwrap();
        let oil = include_str!("../../../configs/media/oil.toml");
        add(&mut library, Kind::Medium, "oil", oil);
        let smooth = "color = \"#ffffff\"\nwarp = 1000\nweft = 1000\nrelief = 0\nirregularity = 0";
        add(&mut library, Kind::Surface, "smooth", smooth);
        let red = "masstone = \"#c02020\"\nscattering = [1e4, 1e4, 1e4]\nyield_stress = 50";
        add(&mut library, Kind::Pigment, "red", red);
        let (surface, medium) = (&library.surfaces["smooth"], &library.media["oil"]);
        let weeks = 2.0e6;
        // Too thin to be kept as a film of its own, just thick enough, and plain.
        for trace in [0.5 * SPLIT, 2.0 * SPLIT, 5.0e-5] {
            let mut canvas = Canvas::new((1, 1), 1.5e-4, surface, medium, true, 1);
            canvas.add_pigment(&library.pigments["red"]);
            canvas.whole().open(0, 1, 0.0, Opens::Covering);
            canvas.whole().lay(0, 0, trace);
            assert_eq!(canvas.wetness(0, f64::from(weeks)), Some(0.0));
            canvas.whole().open(0, 2, weeks, Opens::Covering);
            canvas.whole().lay(0, 0, 5.0e-5);
            assert_eq!(canvas.wetness(0, f64::from(weeks)), Some(1.0), "{trace}");
            let (wet, _) = canvas.can_move(0, weeks);
            assert!(wet >= 5.0e-5, "{trace}: {wet}");
        }
    }
}
