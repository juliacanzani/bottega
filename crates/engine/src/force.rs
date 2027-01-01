//! Force: what passes between the tool and the canvas.
//!
//! Crude on purpose. Paint only leaves the brush, and more of it goes into
//! valleys than onto ridges; nothing already on the canvas is picked up or
//! pushed.

use crate::canvas::Canvas;
use crate::contact::Footprint;

/// Most that a valley raises a cell's share of the paint, and a ridge lowers
/// it, as a factor. By eye.
const MOST_UNEVEN: f64 = 4.0;

/// The paint on the tool.
pub struct Load {
    /// In cubic meters.
    pub volume: f64,
    /// Pigment and its share of the volume.
    pub pigments: Vec<(usize, f64)>,
}

/// Room for working out one press, kept so that each press need not ask for
/// memory.
#[derive(Default)]
pub struct Scratch {
    paint: Vec<(usize, f32)>,
    shares: Vec<f64>,
}

/// Releases part of the load over the footprint. Paint that falls outside the
/// canvas is lost.
pub fn deposit(
    canvas: &mut Canvas,
    mark: u32,
    load: &mut Load,
    released: f64,
    footprint: &Footprint,
    hiding_thickness: f64,
    Scratch { paint, shares }: &mut Scratch,
) {
    if footprint.total <= 0.0 {
        return;
    }
    let volume = load.volume * released;
    load.volume -= volume;
    let (columns, rows) = (canvas.columns as i64, canvas.rows as i64);
    let on_canvas = |x: i64, y: i64| {
        (x >= 0 && y >= 0 && x < columns && y < rows).then(|| (y * columns + x) as usize)
    };
    // Each cell's share, more in valleys and less on ridges.
    shares.clear();
    shares.extend(footprint.cells.iter().map(|&(x, y, share)| {
        on_canvas(x, y).map_or(share, |index| {
            let standing = f64::from(canvas.standing(index, mark));
            share
                * (-standing / hiding_thickness)
                    .exp()
                    .clamp(1.0 / MOST_UNEVEN, MOST_UNEVEN)
        })
    }));
    let total: f64 = shares.iter().sum();
    let per_cell = volume / (canvas.cell * canvas.cell);
    for (&(x, y, even), &share) in footprint.cells.iter().zip(&*shares) {
        let Some(index) = on_canvas(x, y) else {
            continue;
        };
        if share <= 0.0 {
            continue;
        }
        paint.clear();
        paint.extend(
            load.pigments
                .iter()
                .map(|&(pigment, part)| (pigment, (per_cell * share / total * part) as f32)),
        );
        canvas.lay(index, mark, paint);
        canvas.note_even(index, (per_cell * even / footprint.total) as f32);
    }
}
