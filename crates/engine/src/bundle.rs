//! Bundles: groups of hairs that touch and hold paint as one.
//!
//! A brush has the same bundles in every painting. It turns in the hand when it is
//! loaded, so they meet the canvas in another order, and loading gathers them anew.

use std::f64::consts::{PI, TAU};

use crate::config::{Shape, Tool};
use crate::contact::{FRONT, LANES, fade};
use crate::noise::{ease, mix, unit};

/// How far the strips of a round tool take their widths from where the bundles
/// sit in its tip, and not from an even spacing. By eye.
const SCATTER: f64 = 0.6;
/// Share of the bundles that reach the canvas at the lightest touch. By eye.
const LONGEST: f64 = 0.4;
/// Pressure over which a bundle goes from first touch to full contact. By eye.
const SETTLING: f64 = 0.08;
/// How much hairs differ in reach within a bundle, against how much bundles do.
/// By eye.
const HAIRS: f64 = 0.6;
/// Steps from one side of the tool to the other when looking up a bundle.
const STEPS: usize = 2048;

/// The bundles of a tool as one mark meets them.
pub struct Bundles {
    /// From one side of the tool to the other.
    pub order: Vec<usize>,
    /// At each step across the tool, the bundle that touches, the one nearest
    /// beside it, and how far they mingle there: from 0 to a half.
    at: Vec<(usize, usize, f64)>,
    /// Share of the contact that each covers, which come to 1.
    pub area: [f64; LANES],
    /// Share of the load that each holds, which come to 1.
    pub holds: [f64; LANES],
    /// How fast each gives up its paint, against the tool as a whole.
    pub pace: [f64; LANES],
    /// Pressure at which the middle hairs of each first touch. Those that always
    /// do are below 0.
    reach: [f64; LANES],
    /// Pressure between the first and last hairs of one to touch.
    hairs: f64,
}

/// How a tool is turned in the hand when it is taken up for a mark, in radians.
pub fn taken_up(seed: u64) -> f64 {
    TAU * unit(seed, 2)
}

/// A tool's own seed, from its kind and number.
pub fn identity(tool: &str, brush: Option<u32>) -> u64 {
    let name = tool.bytes().fold(0, |seed, b| mix(seed, i64::from(b)));
    mix(name, i64::from(brush.unwrap_or(0)))
}

impl Bundles {
    /// `own` is the tool's identity and `seed` the mark's. `turn` is how far the
    /// tool is turned from the direction of travel, in radians.
    pub fn new(tool: &Tool, own: u64, seed: u64, turn: f64) -> Self {
        let count = tool.bundles;
        let even = |rank: f64| 2.0 * (rank + 0.5) / count as f64 - 1.0;
        let jitter = |index: usize| unit(mix(own, 1), index as i64) - 0.5;
        // Where each bundle sits across the path, from -1 to 1.
        let mut places: Vec<(f64, usize)> = (0..count)
            .map(|index| {
                let place = match tool.shape {
                    // Spread over the tip like seeds in a sunflower.
                    Shape::Round => {
                        let out = ((index as f64 + 0.5) / count as f64).sqrt();
                        let golden = PI * (3.0 - 5.0_f64.sqrt());
                        out * (index as f64 * golden + jitter(index) + turn).sin()
                    }
                    // Turned over or not.
                    Shape::Flat => {
                        let place = even(index as f64 + jitter(index));
                        if turn.cos() >= 0.0 { place } else { -place }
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
            let beside = if across < places[rank].0 {
                rank.saturating_sub(1)
            } else {
                (rank + 1).min(count - 1)
            };
            let apart = (places[beside].0 - places[rank].0).abs();
            let off = (across - places[rank].0).abs();
            let mingled = if apart > 0.0 {
                0.5 * ease((2.0 * off / apart).min(1.0))
            } else {
                0.0
            };
            at.push((bundle, places[beside].1, mingled));
            area[bundle] += match tool.shape {
                Shape::Round => (0..STEPS / 32)
                    .map(|k| fade(across.hypot(middle(k * 32 + 16)), tool.edge))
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
            order: places.iter().map(|place| place.1).collect(),
            at,
            area,
            holds,
            pace,
            reach: std::array::from_fn(|i| {
                tool.reach * (unit(mix(own, 5), i as i64) - LONGEST) / (1.0 - LONGEST)
            }),
            hairs: HAIRS * tool.reach,
        }
    }

    /// The bundle at a place across the tool, from -1 to 1, the one beside it and
    /// how far they mingle.
    pub fn at(&self, across: f64) -> (usize, usize, f64) {
        let step = (0.5 + 0.5 * across) * STEPS as f64;
        self.at[(step.max(0.0) as usize).min(STEPS - 1)]
    }

    /// How fully hairs of a bundle touch at a pressure, from 0 to 1. `hair` is
    /// their place among its hairs from longest at 0 to shortest at 1.
    pub fn contact(&self, bundle: usize, hair: f64, pressure: f64) -> f64 {
        let reach = self.reach[bundle] + self.hairs * (hair - 0.5);
        if reach <= 0.0 {
            return 1.0;
        }
        ((pressure - reach) / SETTLING).clamp(0.0, 1.0)
    }
}
