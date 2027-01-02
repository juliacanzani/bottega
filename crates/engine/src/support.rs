//! The height of the bare support: a primed plain weave, the tooth of paper, or both.

use std::f64::consts::PI;

use rayon::prelude::*;

use crate::config::Surface;
use crate::noise::{DEVIATION, mix, smooth, unit};

/// How far threads wander from straight, in thread widths, at full
/// irregularity. By eye.
const WANDER: f64 = 0.6;
/// Length over which that happens, in threads. By eye.
const WANDER_LENGTH: f64 = 14.0;
/// How much smaller each layer of the tooth is than the one before.
const FINER: f64 = 0.6;

/// Height of each cell in meters, row by row, and how much relief is finer than a cell,
/// as a standard deviation in meters.
pub fn support(
    surface: &Surface,
    seed: u64,
    columns: usize,
    rows: usize,
    cell: f64,
) -> (Vec<f32>, f64) {
    let mut heights = weave(surface, seed, columns, rows, cell);
    let fine = add_tooth(surface, &mut heights, columns, cell, seed);
    (heights, fine)
}

fn weave(surface: &Surface, seed: u64, columns: usize, rows: usize, cell: f64) -> Vec<f32> {
    if surface.relief <= 0.0 {
        return vec![0.0; columns * rows];
    }
    let seed = mix(seed, 0x0077_6561_7665);
    let (warp_seed, weft_seed) = (mix(seed, 1), mix(seed, 2));
    let wander = WANDER * surface.irregularity;
    let mut heights = vec![0.0; columns * rows];
    heights
        .par_chunks_mut(columns)
        .enumerate()
        .for_each(|(row, line)| {
            for (column, height) in line.iter_mut().enumerate() {
                // Position counted in threads.
                let u = (column as f64 + 0.5) * cell * surface.warp;
                let v = (row as f64 + 0.5) * cell * surface.weft;
                let drift = |seed| smooth(seed, u / WANDER_LENGTH, v / WANDER_LENGTH) - 0.5;
                let (u, v) = (u + wander * drift(warp_seed), v + wander * drift(weft_seed));
                let (i, j) = (u.round(), v.round());
                // A thread is at its crown where it passes over the other set, and
                // at its lowest where it passes under.
                let warp = thread(u - i) * (0.5 + 0.5 * (PI * (v + i)).cos());
                let weft = thread(v - j) * (0.5 - 0.5 * (PI * (u + j)).cos());
                let crown = |seed, k: f64| 1.0 - 0.5 * surface.irregularity * unit(seed, k as i64);
                let top = (warp * crown(warp_seed, i)).max(weft * crown(weft_seed, j));
                *height = (surface.relief * top) as f32;
            }
        });
    heights
}

/// Rounded cross-section of a thread, `t` thread widths from its middle.
fn thread(t: f64) -> f64 {
    (PI * t).cos().max(0.0).sqrt()
}

/// Adds the tooth of paper to the height of each cell, and returns how much of it is
/// finer than a cell, as a standard deviation in meters.
///
/// Paper measures as self-affine with an exponent of about 0.5: relief of half the size
/// has half the variance.
fn add_tooth(paper: &Surface, heights: &mut [f32], columns: usize, cell: f64, seed: u64) -> f64 {
    if paper.tooth <= 0.0 {
        return 0.0;
    }
    let seed = mix(seed, 0x0070_6170_6572);
    let sizes: Vec<f64> = std::iter::successors(Some(paper.grain), |size| Some(size * FINER))
        .take_while(|&size| size >= 2.0 * cell)
        .collect();
    // What all sizes down to nothing add up to, as a geometric series.
    let whole = paper.grain / (1.0 - FINER);
    let shown: f64 = sizes.iter().sum();
    let fine = paper.tooth * ((whole - shown) / whole).sqrt();
    let layers: Vec<_> = sizes
        .iter()
        .enumerate()
        .map(|(index, size)| {
            let high = paper.tooth * (size / whole).sqrt() / DEVIATION;
            // Turned, so that the layers' grids line up neither with each other nor with
            // the cells.
            let (sin, cos) = (0.35 + 0.5 * index as f64).sin_cos();
            (mix(seed, index as i64), sin / size, cos / size, high)
        })
        .collect();
    let lines = heights.par_chunks_mut(columns.max(1)).enumerate();
    lines.for_each(|(row, line)| {
        for (column, height) in line.iter_mut().enumerate() {
            let (x, y) = ((column as f64 + 0.5) * cell, (row as f64 + 0.5) * cell);
            let sum = layers.iter().map(|&(seed, sin, cos, high)| {
                high * (smooth(seed, x * cos - y * sin, x * sin + y * cos) - 0.5)
            });
            *height += sum.sum::<f64>() as f32;
        }
    });
    fine
}
