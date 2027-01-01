//! Bundles: groups of hairs that touch and hold paint as one.
//!
//! A brush has the same bundles in every painting. Each mark turns it in the
//! hand, so they meet the canvas in another order, and loading gathers them anew.

use std::f64::consts::{PI, TAU};

use crate::config::{Shape, Tool};
use crate::contact::{FRONT, LANES, fade};
use crate::noise::{mix, unit};

/// How far the strips of a round tool take their widths from where the bundles
/// sit in its tip, and not from an even spacing. By eye.
const SCATTER: f64 = 0.6;
/// Share of the bundles that reach the canvas at the lightest touch. By eye.
const LONGEST: f64 = 0.4;
/// Pressure over which a bundle goes from first touch to full contact. By eye.
const SETTLING: f64 = 0.08;
/// Steps from one side of the tool to the other when looking up a bundle.
const STEPS: usize = 512;

/// The bundles of a tool as one mark meets them.
pub struct Bundles {
    /// Which bundle touches at each step across the tool.
    at: Vec<u8>,
    /// Share of the contact that each covers, which come to 1.
    pub area: [f64; LANES],
    /// Share of the load that each holds, which come to 1.
    pub holds: [f64; LANES],
    /// How fast each gives up its paint, against the tool as a whole.
    pub pace: [f64; LANES],
    /// Pressure at which each first touches.
    reach: [f64; LANES],
}

/// A tool's own seed, from its kind and number.
pub fn identity(tool: &str, brush: Option<u32>) -> u64 {
    let name = tool.bytes().fold(0, |seed, b| mix(seed, i64::from(b)));
    mix(name, i64::from(brush.unwrap_or(0)))
}

impl Bundles {
    /// `own` is the tool's identity and `seed` the mark's.
    pub fn new(tool: &Tool, own: u64, seed: u64) -> Self {
        let count = tool.bundles;
        let even = |rank: f64| 2.0 * (rank + 0.5) / count as f64 - 1.0;
        let jitter = |index: usize| unit(mix(own, 1), index as i64) - 0.5;
        // Where each bundle sits across the path, from -1 to 1.
        let turn = unit(seed, 2);
        let mut places: Vec<(f64, usize)> = (0..count)
            .map(|index| {
                let place = match tool.shape {
                    // Spread over the tip like seeds in a sunflower.
                    Shape::Round => {
                        let out = ((index as f64 + 0.5) / count as f64).sqrt();
                        let golden = PI * (3.0 - 5.0_f64.sqrt());
                        out * (index as f64 * golden + jitter(index) + TAU * turn).sin()
                    }
                    // Turned over or not.
                    Shape::Flat => {
                        let place = even(index as f64 + jitter(index));
                        if turn < 0.5 { place } else { -place }
                    }
                };
                (place, index)
            })
            .collect();
        places.sort_by(|a, b| a.0.total_cmp(&b.0));
        if tool.shape == Shape::Round {
            for (rank, place) in places.iter_mut().enumerate() {
                place.0 = SCATTER * place.0 + (1.0 - SCATTER) * even(rank as f64);
            }
        }

        let middle = |step: usize| 2.0 * (step as f64 + 0.5) / STEPS as f64 - 1.0;
        let mut at = Vec::with_capacity(STEPS);
        let mut area = [0.0; LANES];
        let mut rank = 0;
        for step in 0..STEPS {
            let across = middle(step);
            while rank + 1 < count && across > 0.5 * (places[rank].0 + places[rank + 1].0) {
                rank += 1;
            }
            let bundle = places[rank].1;
            at.push(bundle as u8);
            area[bundle] += match tool.shape {
                Shape::Round => (0..STEPS / 8)
                    .map(|k| fade(across.hypot(middle(k * 8 + 4)), tool.edge))
                    .sum(),
                Shape::Flat => fade(across.abs(), tool.edge) * (1.0 - 0.5 * FRONT),
            };
        }
        let total: f64 = area.iter().sum();
        area.iter_mut().for_each(|a| *a /= total);

        let swing = |seed: u64, index: usize| 2.0 * unit(seed, index as i64) - 1.0;
        let mut holds: [f64; LANES] =
            std::array::from_fn(|i| area[i] * (1.0 + tool.uneven * swing(mix(seed, 3), i)));
        let total: f64 = holds.iter().sum();
        holds.iter_mut().for_each(|h| *h /= total);
        // Uneven among themselves, but the tool as a whole keeps its pace.
        let mut pace: [f64; LANES] =
            std::array::from_fn(|i| 1.0 + tool.uneven * swing(mix(own, 4), i));
        let whole: f64 = pace.iter().zip(holds).map(|(pace, held)| pace * held).sum();
        pace.iter_mut().for_each(|p| *p /= whole);
        Self {
            at,
            area,
            holds,
            pace,
            reach: std::array::from_fn(|i| {
                let short = (unit(mix(own, 5), i as i64) - LONGEST) / (1.0 - LONGEST);
                tool.reach * short.max(0.0)
            }),
        }
    }

    /// The bundle at a place across the tool, from -1 to 1.
    pub fn at(&self, across: f64) -> usize {
        let step = (0.5 + 0.5 * across) * STEPS as f64;
        usize::from(self.at[(step.max(0.0) as usize).min(STEPS - 1)])
    }

    /// How fully a bundle touches at a pressure, from 0 to 1.
    pub fn contact(&self, bundle: usize, pressure: f64) -> f64 {
        if self.reach[bundle] <= 0.0 {
            return 1.0;
        }
        ((pressure - self.reach[bundle]) / SETTLING).clamp(0.0, 1.0)
    }
}
