//! The height of the bare support: a primed plain weave.

use std::f64::consts::PI;

use rayon::prelude::*;

use crate::config::Surface;
use crate::noise::{mix, smooth, unit};

/// How far threads wander from straight, in thread widths, at full
/// irregularity. By eye.
const WANDER: f64 = 0.6;
/// Length over which that happens, in threads. By eye.
const WANDER_LENGTH: f64 = 14.0;

/// Height of each cell in meters, row by row.
pub fn weave(surface: &Surface, seed: u64, columns: usize, rows: usize, cell: f64) -> Vec<f32> {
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
