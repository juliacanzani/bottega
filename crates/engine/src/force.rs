//! Force: what passes between the tool and the canvas.
//!
//! Crude on purpose. Paint leaves the brush, more of it into valleys than onto
//! ridges. The hairs lift wet paint from beneath, carry it along in lanes and
//! lay it down again; nothing is pushed aside.

use crate::canvas::Canvas;
use crate::contact::{Footprint, LANES};

/// Most that a valley raises a cell's share of the paint, and a ridge lowers
/// it, as a factor. By eye.
const MOST_UNEVEN: f64 = 4.0;

/// The paint on the tool, by the canvas's planes.
pub struct Load {
    /// Of the paint it was loaded with, in cubic meters.
    pub volume: f64,
    /// Pigment and its share of that volume.
    pub pigments: Vec<(usize, f64)>,
    /// Paint lifted from the canvas, in cubic meters: lane by lane, each with
    /// every pigment.
    pub lifted: Vec<f64>,
}

/// One press of the tool.
pub struct Press {
    /// Share of its load that it gives up.
    pub released: f64,
    /// Share of the paint in its hairs that they let go of.
    pub let_go: f64,
    /// Wet paint that it lifts, in meters of thickness.
    pub lift: f64,
    /// On the paint clock, in seconds.
    pub now: f32,
    pub hiding_thickness: f64,
    /// How strongly it stirs wet paint in place of covering it, or 0.
    pub stirs: f64,
}

/// Room for working out one press, kept so that each press need not ask for
/// memory.
#[derive(Default)]
pub struct Scratch {
    shares: Vec<f64>,
    /// What each lane lets go of over a cell of whole share, in meters of each
    /// pigment.
    given: Vec<f32>,
}

/// Exchanges paint over the footprint. Paint that falls outside the canvas is
/// lost.
pub fn exchange(
    canvas: &mut Canvas,
    mark: u32,
    load: &mut Load,
    press: &Press,
    footprint: &Footprint,
    Scratch { shares, given }: &mut Scratch,
) {
    if footprint.total <= 0.0 {
        return;
    }
    let volume = load.volume * press.released;
    load.volume -= volume;
    let (columns, rows) = (canvas.columns as i64, canvas.rows as i64);
    let on_canvas = |x: i64, y: i64| {
        (x >= 0 && y >= 0 && x < columns && y < rows).then(|| (y * columns + x) as usize)
    };
    // Each cell's share, more in valleys and less on ridges.
    let mut lanes = [0.0_f64; LANES];
    shares.clear();
    shares.extend(footprint.cells.iter().map(|&(x, y, share, lane)| {
        lanes[lane] += share;
        on_canvas(x, y).map_or(share, |index| {
            canvas.open(index, mark, press.now, press.stirs > 0.0);
            let standing = f64::from(canvas.standing(index));
            share
                * (-standing / press.hiding_thickness)
                    .exp()
                    .clamp(1.0 / MOST_UNEVEN, MOST_UNEVEN)
        })
    }));
    let total: f64 = shares.iter().sum();
    let cell_area = canvas.cell * canvas.cell;
    let per_cell = volume / cell_area;

    // The hairs let go of paint lifted before this press, never in the same
    // place.
    let pigments = load.lifted.len() / LANES;
    given.clear();
    for (held, lane) in load.lifted.chunks_mut(pigments.max(1)).zip(lanes) {
        given.extend(held.iter_mut().map(|paint| {
            // A lane that touches nothing keeps its paint.
            if lane <= 0.0 {
                return 0.0;
            }
            let gone = *paint * press.let_go;
            *paint -= gone;
            (gone / lane / cell_area) as f32
        }));
    }
    for (&(x, y, even, lane), &share) in footprint.cells.iter().zip(&*shares) {
        let Some(index) = on_canvas(x, y) else {
            continue;
        };
        if share <= 0.0 {
            continue;
        }
        let lane = lane * pigments..(lane + 1) * pigments;
        let held = &mut load.lifted[lane.clone()];
        let take = |pigment: usize, thickness: f32| {
            held[pigment] += f64::from(thickness) * cell_area;
        };
        if press.stirs > 0.0 {
            let share = 1.0 - (-press.stirs * even).exp();
            canvas.stir(index, share as f32, press.now, take);
        } else {
            canvas.lift(index, (press.lift * even) as f32, press.now, take);
        }
        for (pigment, &thickness) in given[lane].iter().enumerate() {
            if thickness > 0.0 {
                canvas.lay(index, pigment, thickness * even as f32);
                canvas.note_even(index, thickness * even as f32);
            }
        }
        for &(pigment, part) in &load.pigments {
            canvas.lay(index, pigment, (per_cell * share / total * part) as f32);
        }
        canvas.note_even(index, (per_cell * even / footprint.total) as f32);
    }
}
