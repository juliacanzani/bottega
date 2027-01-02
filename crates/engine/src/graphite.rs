//! Graphite pencils, on paper or any other dry surface. Nothing flows or dries: a stroke rubs lead off on the
//! tooth of the paper and presses the paper down.
//!
//! Numbers come from `research/other-media.md` and
//! `research/graphite-saturation-sheen-and-grooves.md`.

use bottega_score::Mark;
use serde::Deserialize;

use crate::canvas::Canvas;
use crate::config::Surface;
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
/// Share of light that a flake of graphite mirrors head on, from its optical constants
/// (Djurisic and Li, 1999).
pub(crate) const MIRRORS: f32 = 0.32;
/// How far flakes tilt where graphite covers all of the paper, as a root mean square
/// slope times the square root of 2. Fitted to what was measured of 8B strokes: 16 to 23
/// units of gloss at 60 degrees, and no more than 4.8% of the light from 45 degrees.
pub(crate) const FLAT: f32 = 0.175;
/// The same where it covers hardly any, and flakes cling to single fibers. By eye.
pub(crate) const LOOSE: f32 = 0.3;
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
/// How far a surface gives way at most and how stiff it is, in meters and pascals, where
/// it does not say. By eye.
const FIRM: (f64, f64) = (5.0e-6, 4.5e6);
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
    gives: Gives,
}

impl Layer {
    pub(crate) fn new(cells: usize, surface: &Surface, fine: f64) -> Self {
        Self {
            covered: vec![0.0; cells],
            dented: vec![0.0; cells],
            passes: vec![(f32::NEG_INFINITY, 0.0); cells],
            gone: 0.0,
            gives: Gives::new(surface, fine.max(FINEST)),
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
                        height: height - DOME * out * out,
                        dented: f64::from(self.dented(at)),
                        bears: 0.0,
                        sheds: 0.0,
                    });
                }
            }
        }
    }

    /// Rubs lead off on the cells beneath the point, and presses them down, for `part`
    /// of a pass.
    fn rub(&mut self, pencil: &Pencil, pressure: f64, part: f64, touched: &mut [Touched]) {
        rest(touched, pencil.bears(pressure), &self.graphite().gives);
        // Lead comes off by how hard each spot is pressed.
        shed(touched, pencil.covers(pressure));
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
            let fresh = (1.0 - *before) * (cell.sheds * part * cell.inside) as f32;
            *covered = (*covered + fresh).min(1.0);
            if !bare {
                continue;
            }
            let before = layer.dented[cell.at];
            let dent = self.surface.dent(cell.bears) as f32;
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
    /// Height of the paper against the point's own shape, in meters.
    height: f64,
    /// How far it has been pressed down for good, in meters.
    dented: f64,
    /// How hard the point presses it, in pascals.
    bears: f64,
    /// Share of it that a whole pass covers.
    sheds: f64,
}

/// How hard a surface pushes back, in pascals, by how far something is pressed into it.
struct Gives {
    /// Distance between the entries, in meters. The first is for `-REACH` times the fine
    /// relief, where hardly anything touches.
    step: f64,
    first: f64,
    /// For a spot that only springs, since it was pressed harder before.
    springs: Vec<f64>,
    /// For a fresh one, which springs and is dented too.
    fresh: Vec<f64>,
}

/// How far below the middle height of a spot its finer relief is felt, as a multiple of
/// that relief.
const REACH: f64 = 4.0;
/// How many entries it has.
const ENTRIES: usize = 1024;
/// Most pressure that a spot bears, in pascals. Harder than any lead, which would give
/// way first.
const HARDEST: f64 = 1.0e9;

impl Gives {
    /// By the law measured for paper, each spot springs by
    /// `most * (1 - exp(-pressure / stiff))`. What stays dented comes on top.
    fn new(surface: &Surface, fine: f64) -> Self {
        let (most, stiff) = surface.spring().unwrap_or(FIRM);
        let first = -REACH * fine;
        let step = (2.0 * most - first) / ENTRIES as f64;
        let table = |dents: bool| {
            let entry = |index: usize| {
                // How far in a spot is pressed on average over its finer relief.
                let over = 1.702 * (first + index as f64 * step) / fine;
                let into = fine / 1.702
                    * if over > 30.0 {
                        over
                    } else {
                        over.exp().ln_1p()
                    };
                let (mut low, mut high) = (0.0, HARDEST);
                for _ in 0..50 {
                    let pressure = 0.5 * (low + high);
                    let sprung = -most * (-pressure / stiff).exp_m1();
                    let dented = if dents { surface.dent(pressure) } else { 0.0 };
                    if sprung + dented < into {
                        low = pressure;
                    } else {
                        high = pressure;
                    }
                }
                high
            };
            (0..=ENTRIES).map(entry).collect()
        };
        Self {
            step,
            first,
            springs: table(false),
            fresh: table(true),
        }
    }

    /// The pressure on a spot pressed in this far from where it lies now, which is
    /// `dented` below where it lay at first.
    fn bears(&self, into: f64, dented: f64) -> f64 {
        let read = |table: &[f64], into: f64| {
            let at = ((into - self.first) / self.step).clamp(0.0, ENTRIES as f64 - 1e-6);
            let (index, share) = (at as usize, at.fract());
            table[index] + (table[index + 1] - table[index]) * share
        };
        // A dented spot springs until it is pressed harder than it was before.
        read(&self.springs, into).min(read(&self.fresh, into + dented))
    }
}

/// Presses the point down until the surface beneath it pushes back with a mean
/// pressure. Each spot gives way on its own.
fn rest(touched: &mut [Touched], mean: f64, gives: &Gives) {
    let wanted: f64 = mean * touched.iter().map(|cell| cell.inside).sum::<f64>();
    let heights = || touched.iter().map(|cell| cell.height);
    let reach = gives.step * ENTRIES as f64;
    let mut low = heights().fold(f64::INFINITY, f64::min) - reach;
    let mut high = heights().fold(f64::NEG_INFINITY, f64::max) - gives.first;
    for _ in 0..16 {
        let level = 0.5 * (low + high);
        let met: f64 = touched
            .iter()
            .map(|cell| cell.inside * gives.bears(cell.height - level, cell.dented))
            .sum();
        if met > wanted {
            low = level;
        } else {
            high = level;
        }
    }
    for cell in touched {
        cell.bears = gives.bears(cell.height - high, cell.dented);
    }
}

/// Shares lead out over the cells by how hard each is pressed, so that `share` of them
/// is covered in all. What a full cell cannot hold goes to the others.
fn shed(touched: &mut [Touched], share: f64) {
    let (mut wanted, mut pressed) = (0.0, 0.0);
    for cell in touched.iter() {
        wanted += share * cell.inside;
        pressed += cell.inside * cell.bears;
    }
    let mut each = wanted / pressed.max(f64::MIN_POSITIVE);
    for _ in 0..8 {
        let shed: f64 = touched
            .iter()
            .map(|cell| cell.inside * (each * cell.bears).min(MOST))
            .sum();
        each *= wanted / shed.max(f64::MIN_POSITIVE);
    }
    for cell in touched {
        cell.sheds = (each * cell.bears).min(MOST);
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
