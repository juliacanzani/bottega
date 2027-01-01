//! What is on each brush between marks.

use std::collections::BTreeMap;

use crate::config::Tool;
use crate::force::Load;

/// Thickness that a full load is laid at where a stroke begins, in meters.
const FULL_THICKNESS: f64 = 1.0e-4;
/// Shares closer than this are one recipe written in two ways.
const SAME: f64 = 1.0e-9;

/// Volume of paint that fills a brush, in cubic meters.
pub fn full_load(tool: &Tool) -> f64 {
    FULL_THICKNESS * tool.width * tool.release_length
}

/// Pigments and their shares, which come to 1.
type Recipe = Vec<(usize, f64)>;

/// A used brush.
struct Held {
    /// What it was last loaded with, before any older paint tinted it.
    recipe: Recipe,
    paint: Load,
}

/// The brushes that are not clean, by tool and number.
#[derive(Default)]
pub struct Brushes(BTreeMap<(String, u32), Held>);

impl Brushes {
    /// Loads a brush up to `volume`. The color it was last given is topped up.
    /// Any other color comes after most of the old paint is shed, and is tinted
    /// by the remnant.
    pub fn load(&self, brush: &(String, u32), tool: &Tool, recipe: &Recipe, volume: f64) -> Load {
        let mut pigments: BTreeMap<usize, f64> = BTreeMap::new();
        let mut kept = 0.0;
        if let Some(held) = self.0.get(brush) {
            kept = held.paint.volume.min(volume);
            if !same(&held.recipe, recipe) {
                kept = kept.min(tool.remnant * full_load(tool));
            }
            for &(pigment, share) in &held.paint.pigments {
                *pigments.entry(pigment).or_default() += share * kept / volume;
            }
        }
        for &(pigment, share) in recipe {
            *pigments.entry(pigment).or_default() += share * (volume - kept) / volume;
        }
        Load {
            volume,
            pigments: pigments.into_iter().filter(|&(_, s)| s > 0.0).collect(),
        }
    }

    /// Puts a brush down with what a mark left on it.
    pub fn put_down(&mut self, brush: (String, u32), recipe: Recipe, paint: Load) {
        self.0.insert(brush, Held { recipe, paint });
    }

    pub fn clean(&mut self, brush: &(String, u32)) {
        self.0.remove(brush);
    }
}

fn same(a: &Recipe, b: &Recipe) -> bool {
    let within = |a: &Recipe, b: &Recipe| {
        a.iter().all(|(pigment, share)| {
            b.iter()
                .any(|(p, s)| p == pigment && (s - share).abs() < SAME)
        })
    };
    within(a, b) && within(b, a)
}
