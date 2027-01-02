//! Graphite pencils, on paper or any other dry surface. Nothing flows or dries: a stroke rubs lead off on the
//! tooth of the paper and presses the paper down.
//!
//! Numbers come from `research/other-media.md` and
//! `research/graphite-saturation-sheen-and-grooves.md`.

use bottega_score::Mark;
use serde::Deserialize;

use crate::canvas::Canvas;
use crate::noise::{DEVIATION, mix, smooth};
use crate::optics::Band;
use crate::perform::Route;

/// Force at full pressure, in newtons. People writing and drawing on a screen pressed
/// with about 0.8 to 3.2.
const FULL_FORCE: f64 = 3.2;
/// Share of the track covered, for each part of it that the lead would touch if only
/// the lead gave way. Measured on printer paper; above 1 because the crumbs spread.
const SPREADS: f64 = 6.6;
/// Light that solid graphite gives back. Strokes of 8B measured 4.8%.
const GRAPHITE: Band = [0.048, 0.048, 0.050];
/// How much higher the rim of a worn point sits than its middle, in meters. By eye.
const DOME: f64 = 1.4e-5;
/// How a free hand strays: how far to each side, as a standard deviation, and over what
/// length, both in meters. First the slow drift of the arm, then the tremor of the hand.
/// By eye. Hands tremble about ten times a second, which at a drawing pace is every
/// centimeter or so.
const STRAYS: [(f64, f64); 2] = [(1.6e-4, 3.0e-2), (4.5e-5, 7.0e-3)];
/// The same for how hard it presses, as a share of the pressure.
const WAVERS: (f64, f64) = (0.12, 9.0e-3);
/// The same for where each side of the point ends, as a share of its radius: a worn
/// point is not round, and its rim crumbles. A ruler does not help that.
const CRUMBLES: (f64, f64) = (0.14, 6.0e-4);
/// Least relief finer than a cell that a surface has, as a standard deviation in meters.
/// By eye, for surfaces that do not say.
const FINEST: f64 = 1.0e-6;
/// Most of a cell that one pass covers.
const MOST: f64 = 0.995;

/// A pencil, by its lead.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pencil {
    /// Hardness of the lead, in pascals.
    pub hardness: f64,
    /// Width of the worn point where it touches, in meters. Soft leads wear broader.
    pub point: f64,
}

impl Pencil {
    /// Share of a fresh track that one pass covers, at a pressure from 0 to 1.
    pub fn covers(&self, pressure: f64) -> f64 {
        (SPREADS * self.bears(pressure) / self.hardness).min(MOST)
    }

    /// How the middle of a fresh track looks over a color, at a pressure from 0 to 1.
    pub fn shade(&self, pressure: f64, beneath: Band) -> Band {
        seen(self.covers(pressure) as f32, beneath)
    }

    /// Mean pressure beneath the point, in pascals.
    fn bears(&self, pressure: f64) -> f64 {
        let radius = 0.5 * self.point;
        pressure * FULL_FORCE / (std::f64::consts::PI * radius * radius)
    }
}

/// The graphite on a surface.
pub(crate) struct Layer {
    /// Share of each cell covered by graphite.
    pub covered: Vec<f32>,
    /// How far each cell has been pressed down for good, in meters.
    pub dented: Vec<f32>,
    /// How far pencils had gone in all when the last pass over each cell began, in
    /// meters, and how much of the cell was covered then.
    passes: Vec<(f32, f32)>,
    /// How far pencils have gone in all, in meters.
    gone: f64,
}

impl Layer {
    pub(crate) fn new(cells: usize) -> Self {
        Self {
            covered: vec![0.0; cells],
            dented: vec![0.0; cells],
            passes: vec![(f32::NEG_INFINITY, 0.0); cells],
            gone: 0.0,
        }
    }
}

impl Canvas {
    /// Draws a mark, by hand or along a ruler. Only its path and its pressure matter to
    /// a pencil.
    pub(crate) fn draw(&mut self, mark: &Mark, pencil: &Pencil, seed: u64) {
        // Smooth noise along the way, a different one for each `of`.
        let strays = |of: i64, (far, length): (f64, f64), at: f64| {
            (smooth(mix(seed, of), at / length, 0.5) - 0.5) * far / DEVIATION
        };
        let free = if mark.ruled { 0.0 } else { 1.0 };
        let route = Route::new(mark, self.cell);
        let steps = (route.length / (0.5 * self.cell)).ceil().max(1.0);
        let step = route.length / steps;
        // Mean length of a round contact along the way it goes. A dot is one pass.
        let along = 0.25 * std::f64::consts::PI * pencil.point;
        let part = if step > 0.0 { step / along } else { 1.0 };
        let mut touched = Vec::new();
        let now = mark.start as f32;
        // Far enough from the mark before to be another pass.
        self.graphite().gone += 2.0 * pencil.point;
        for index in 0..steps as usize {
            let position = (index as f64 + 0.5) / steps;
            let traveled = position * route.length;
            self.graphite().gone += step;
            let wavers = 1.0 + free * strays(0, WAVERS, traveled);
            let pressure = (mark.pressure.at(position) * wavers).min(1.0);
            if pressure > 0.0 {
                let (at, heading) = route.at(traveled);
                let aside = heading.turn_90();
                let drift = strays(1, STRAYS[0], traveled) + strays(2, STRAYS[1], traveled);
                let radius = 0.5 * pencil.point;
                let [left, right] =
                    [3, 4].map(|side| radius * (1.0 + strays(side, CRUMBLES, traveled)));
                let at = at + aside * (free * drift + 0.5 * (right - left));
                let radius = 0.5 * (left + right);
                self.under_point((at.x, at.y), radius, now, &mut touched);
                self.rub(pencil, pressure, part, &mut touched);
            }
        }
    }

    /// Finds the cells beneath the point that graphite can hold to, which wet paint is
    /// not.
    fn under_point(
        &mut self,
        (x, y): (f64, f64),
        radius: f64,
        now: f32,
        touched: &mut Vec<Touched>,
    ) {
        let cell = self.cell;
        let span = |at: f64, cells: usize| {
            let from = ((at - radius) / cell - 1.0).max(0.0) as usize;
            let to = ((at + radius) / cell + 1.0).clamp(0.0, cells as f64) as usize;
            from..to
        };
        touched.clear();
        for row in span(y, self.rows) {
            for column in span(x, self.columns) {
                let (dx, dy) = (
                    (column as f64 + 0.5) * self.cell - x,
                    (row as f64 + 0.5) * self.cell - y,
                );
                let out = dx.hypot(dy);
                let inside = ((radius - out) / self.cell + 0.5).clamp(0.0, 1.0);
                let at = row * self.columns + column;
                if inside > 0.0 && self.close(at, now) {
                    let out = (out / radius).min(1.0);
                    let height = f64::from(self.support[at] + self.thickness(at));
                    touched.push(Touched {
                        at,
                        inside,
                        out,
                        height: height - DOME * out * out,
                        bears: 0.0,
                    });
                }
            }
        }
    }

    /// Rubs lead off on the cells beneath the point, and presses them down, for `part`
    /// of a pass.
    fn rub(&mut self, pencil: &Pencil, pressure: f64, part: f64, touched: &mut [Touched]) {
        let share = pencil.covers(pressure);
        rest(touched, share, self.fine.max(FINEST));
        let mean = pencil.bears(pressure);
        for cell in touched.iter() {
            let bare = self.thickness(cell.at) <= 0.0;
            let layer = self.graphite();
            let covered = &mut layer.covered[cell.at];
            let gone = layer.gone as f32;
            let (began, before) = &mut layer.passes[cell.at];
            if gone - *began > 1.5 * pencil.point as f32 {
                (*began, *before) = (gone, *covered);
            }
            // Within a pass, touch adds up. One pass lands on another by chance.
            let fresh = (1.0 - *before) * (cell.bears * part * cell.inside) as f32;
            *covered = (*covered + fresh).min(1.0);
            if !bare {
                continue;
            }
            // A round point presses hardest in the middle, and the tops of the tooth
            // carry more of it than the hollows.
            let carries = cell.bears / share;
            let carries = 2.0 * carries / (1.0 + carries);
            let round = 1.5 * (1.0 - cell.out * cell.out).sqrt();
            let before = layer.dented[cell.at];
            let dent = self.surface.dent(mean * round * carries) as f32;
            if dent > before {
                self.graphite().dented[cell.at] = dent;
                self.support[cell.at] -= dent - before;
            }
        }
    }
}

/// A cell beneath the point.
struct Touched {
    at: usize,
    /// Share of the cell beneath the point.
    inside: f64,
    /// Distance from the middle of the point, as a share of its radius.
    out: f64,
    /// Height of the paper against the point's own shape, in meters.
    height: f64,
    /// Share of the cell that touches the point.
    bears: f64,
}

/// Lowers the point until it touches `share` of the cells beneath it, the highest
/// first.
fn rest(touched: &mut [Touched], share: f64, fine: f64) {
    let bears = |height: f64, level: f64| {
        // Close to how much of a bell curve lies above a level.
        1.0 / (1.0 + (1.702 * (level - height) / fine).exp())
    };
    let wanted: f64 = share * touched.iter().map(|cell| cell.inside).sum::<f64>();
    let heights = || touched.iter().map(|cell| cell.height);
    let mut low = heights().fold(f64::INFINITY, f64::min) - 8.0 * fine;
    let mut high = heights().fold(f64::NEG_INFINITY, f64::max) + 8.0 * fine;
    for _ in 0..20 {
        let level = 0.5 * (low + high);
        let met: f64 = touched
            .iter()
            .map(|cell| cell.inside * bears(cell.height, level))
            .sum();
        if met > wanted {
            low = level;
        } else {
            high = level;
        }
    }
    for cell in touched {
        cell.bears = bears(cell.height, high);
    }
}

/// Color of a cell partly covered by flecks.
///
/// The flecks are finer than light travels inside paper, so light that enters between
/// them is often caught on its way out, and the cell looks darker than the share covered
/// (Yule and Nielsen's rule for halftone dots, with n = 2).
pub(crate) fn seen(covered: f32, beneath: Band) -> Band {
    std::array::from_fn(|band| {
        let bare = beneath[band].sqrt();
        let root = bare + (GRAPHITE[band].sqrt() - bare) * covered;
        root * root
    })
}
