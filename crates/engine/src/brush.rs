//! What is on each brush between marks.

use std::collections::BTreeMap;

use bottega_score::{Cleaning, Mark};

use crate::config::{Library, Tool};
use crate::contact::LANES;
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

/// Paint on a brush.
#[derive(Debug, Clone, Default)]
pub struct Paint {
    /// Of the paint it was loaded with, in cubic meters.
    pub(crate) volume: f64,
    /// What that paint is made of.
    pub(crate) shares: Shares,
    /// Paint lifted from the canvas, in cubic meters of each pigment in each
    /// lane of the brush.
    pub(crate) lifted: Vec<(String, [f64; LANES])>,
    /// How the brush is held against the canvas, in radians. None until it has
    /// made a mark with this paint.
    pub(crate) turned: Option<f64>,
}

impl Paint {
    fn total(&self) -> f64 {
        let lifted = self.lifted.iter().flat_map(|(_, lanes)| lanes);
        self.volume + lifted.sum::<f64>()
    }

    /// Everything in it, worked together.
    fn mixed(&self) -> Shares {
        let total = self.total();
        let mut all: BTreeMap<&str, f64> = BTreeMap::new();
        for (pigment, share) in &self.shares {
            *all.entry(pigment).or_default() += share * self.volume;
        }
        for (pigment, lanes) in &self.lifted {
            *all.entry(pigment).or_default() += lanes.iter().sum::<f64>();
        }
        all.into_iter()
            .filter(|&(_, volume)| volume > 0.0)
            .map(|(pigment, volume)| (pigment.to_owned(), volume / total))
            .collect()
    }
}

/// A used brush.
#[derive(Debug, Clone)]
pub struct Held {
    /// What it was last loaded with, before any other paint tinted it. Empty if
    /// it only lifted paint from the canvas.
    pub recipe: Shares,
    paint: Paint,
}

impl Held {
    /// What is on it, all worked together.
    pub fn mixed(&self) -> Shares {
        self.paint.mixed()
    }

    /// Volume of it, in cubic meters.
    pub fn volume(&self) -> f64 {
        self.paint.total()
    }

    /// Share of its paint that is not what it was last loaded with: older paint,
    /// and paint lifted from the canvas.
    pub fn other(&self) -> f64 {
        let mixed = self.mixed();
        let of = |pigment: &str| {
            mixed
                .iter()
                .find(|(p, _)| p == pigment)
                .map_or(0.0, |p| p.1)
        };
        let most = self
            .recipe
            .iter()
            .map(|(pigment, share)| of(pigment) / share);
        (1.0 - most.fold(1.0, f64::min)).max(0.0)
    }
}

/// The brushes that are not clean, by tool and number.
#[derive(Debug, Clone, Default)]
pub struct Brushes(BTreeMap<(String, u32), Held>);

impl Brushes {
    /// What is on the brush as a mark begins: the mark's recipe, tinted by what
    /// was there.
    ///
    /// The color it was last given is topped up. Any other color comes after
    /// most of the old paint is shed. A mark without paint is made with the
    /// brush as it is. One without a brush number is made with a clean brush.
    pub(crate) fn load(&self, mark: &Mark, tool: &Tool) -> Paint {
        let held = self.held(mark);
        if mark.pigments.is_empty() {
            return held.map(|held| held.paint.clone()).unwrap_or_default();
        }
        let recipe = shares(&mark.pigments);
        let Some(held) = held else {
            return Paint {
                volume: mark.load,
                shares: recipe,
                ..Paint::default()
            };
        };
        let mut kept = held.paint.total().min(mark.load);
        if !same(&held.recipe, &recipe) {
            kept = kept.min(tool.remnant * full_load(tool));
        }
        kept /= mark.load;
        let mut paint: BTreeMap<String, f64> = BTreeMap::new();
        for (pigment, share) in held.mixed() {
            *paint.entry(pigment).or_default() += share * kept;
        }
        for (pigment, share) in recipe {
            *paint.entry(pigment).or_default() += share * (1.0 - kept);
        }
        Paint {
            volume: mark.load,
            shares: paint.into_iter().filter(|&(_, s)| s > 0.0).collect(),
            ..Paint::default()
        }
    }

    /// Puts a brush away with what is left on it after a mark.
    pub(crate) fn keep(&mut self, mark: &Mark, paint: Paint) {
        let Some(number) = mark.brush else {
            return;
        };
        let recipe = match self.held(mark) {
            _ if !mark.pigments.is_empty() => shares(&mark.pigments),
            Some(held) => held.recipe.clone(),
            None => Shares::new(),
        };
        if paint.total() > 0.0 {
            let brush = (mark.tool.clone(), number);
            self.0.insert(brush, Held { recipe, paint });
        }
    }

    /// Makes a mark without a canvas, as far as the brush is concerned. Returns
    /// what was on it as the mark began, all worked together. What it would lift
    /// from wet paint is not known here and is left out.
    pub fn take(&mut self, mark: &Mark, tool: &Tool, library: &Library, cell: f64) -> Shares {
        let mut paint = self.load(mark, tool);
        let began = paint.mixed();
        let own = (paint.volume, library.stiffness(&paint.shares));
        paint.volume *= left_on_tool(mark, tool, own, cell);
        self.keep(mark, paint);
        began
    }

    fn held(&self, mark: &Mark) -> Option<&Held> {
        self.0.get(&(mark.tool.clone(), mark.brush?))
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
