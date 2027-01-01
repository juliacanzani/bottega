//! What is on each brush between marks.

use std::collections::BTreeMap;

use bottega_score::{Cleaning, Mark};

use crate::config::Tool;
use crate::perform::left_on_tool;

/// Thickness that a full load is laid at where a stroke begins, in meters.
const FULL_THICKNESS: f64 = 1.0e-4;
/// Shares closer than this are one recipe written in two ways.
const SAME: f64 = 1.0e-9;

/// Volume of paint that fills a brush, in cubic meters.
pub fn full_load(tool: &Tool) -> f64 {
    FULL_THICKNESS * tool.width * tool.release_length
}

/// Pigments and their shares, which come to 1.
pub type Shares = Vec<(String, f64)>;

/// A used brush.
#[derive(Debug, Clone)]
pub struct Held {
    /// What it was last loaded with, before older paint tinted it.
    pub recipe: Shares,
    /// Share of its paint that is older than that.
    pub older: f64,
    paint: Shares,
    volume: f64,
}

/// The brushes that are not clean, by tool and number.
#[derive(Debug, Clone, Default)]
pub struct Brushes(BTreeMap<(String, u32), Held>);

impl Brushes {
    /// Loads the brush a mark is made with and makes the mark with it, as far as
    /// the brush is concerned. Returns what the brush was loaded with in the
    /// end: the mark's recipe, tinted by what was on the brush.
    ///
    /// The color it was last given is topped up. Any other color comes after
    /// most of the old paint is shed. A mark without a brush number is made with
    /// a clean brush that is not kept.
    pub fn take(&mut self, mark: &Mark, tool: &Tool, cell: f64) -> Shares {
        let recipe = shares(&mark.pigments);
        let Some(number) = mark.brush else {
            return recipe;
        };
        let brush = (mark.tool.clone(), number);
        let mut paint: BTreeMap<String, f64> = BTreeMap::new();
        let (mut kept, mut older) = (0.0, 0.0);
        if let Some(held) = self.0.get(&brush) {
            kept = held.volume.min(mark.load);
            if same(&held.recipe, &recipe) {
                older = held.older;
            } else {
                kept = kept.min(tool.remnant * full_load(tool));
                older = 1.0;
            }
            kept /= mark.load;
            older *= kept;
            for (pigment, share) in &held.paint {
                *paint.entry(pigment.clone()).or_default() += share * kept;
            }
        }
        for (pigment, share) in &recipe {
            *paint.entry(pigment.clone()).or_default() += share * (1.0 - kept);
        }
        let paint: Shares = paint.into_iter().filter(|&(_, s)| s > 0.0).collect();
        let held = Held {
            recipe,
            older,
            paint: paint.clone(),
            volume: mark.load * left_on_tool(mark, tool, cell),
        };
        self.0.insert(brush, held);
        paint
    }

    pub fn clean(&mut self, cleaning: &Cleaning) {
        for brush in &cleaning.brushes {
            self.0.remove(brush);
        }
    }

    /// The brushes with paint on them.
    pub fn used(&self) -> impl Iterator<Item = (&(String, u32), &Held)> {
        self.0.iter()
    }
}

fn shares(pigments: &[(String, f64)]) -> Shares {
    let parts: f64 = pigments.iter().map(|(_, parts)| parts).sum();
    pigments
        .iter()
        .map(|(name, part)| (name.clone(), part / parts))
        .collect()
}

/// Whether two recipes are one color, however they are written.
pub fn same(a: &Shares, b: &Shares) -> bool {
    let within = |a: &Shares, b: &Shares| {
        a.iter().all(|(pigment, share)| {
            b.iter()
                .any(|(p, s)| p == pigment && (s - share).abs() < SAME)
        })
    };
    within(a, b) && within(b, a)
}
