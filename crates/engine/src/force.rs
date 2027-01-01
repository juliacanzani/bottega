//! Force: what passes between the tool and the canvas.
//!
//! Crude on purpose. Paint only leaves the brush; nothing is picked up or
//! pushed.

use crate::canvas::Canvas;
use crate::contact::Footprint;

/// The paint on the tool.
pub struct Load {
    /// In cubic meters.
    pub volume: f64,
    /// Pigment and its share of the volume.
    pub pigments: Vec<(usize, f64)>,
}

/// Releases part of the load over the footprint. Paint that falls outside the
/// canvas is lost.
pub fn deposit(
    canvas: &mut Canvas,
    mark: u32,
    load: &mut Load,
    released: f64,
    footprint: &Footprint,
    paint: &mut Vec<(usize, f32)>,
) {
    if footprint.total <= 0.0 {
        return;
    }
    let volume = load.volume * released;
    load.volume -= volume;
    let thickness = volume / (footprint.total * canvas.cell * canvas.cell);
    let (columns, rows) = (canvas.columns as i64, canvas.rows as i64);
    for &(x, y, share) in &footprint.cells {
        if x < 0 || y < 0 || x >= columns || y >= rows || share <= 0.0 {
            continue;
        }
        paint.clear();
        paint.extend(
            load.pigments
                .iter()
                .map(|&(pigment, part)| (pigment, (thickness * share * part) as f32)),
        );
        canvas.lay((y * columns + x) as usize, mark, paint);
    }
}
