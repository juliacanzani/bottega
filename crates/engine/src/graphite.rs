//! Pencils and crayons, on paper or any other dry surface. Nothing flows or dries: a stroke rubs lead off on the
//! tooth of the paper and presses the paper down.
//!
//! Numbers come from `research/other-media.md` and
//! `research/graphite-saturation-sheen-and-grooves.md`.

use bottega_score::{MOST_TILT, Mark};
use kurbo::{Point, Vec2};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::f64::consts::FRAC_PI_2;

use crate::canvas::Canvas;
use crate::config::{Pigment, Surface};
use crate::contact::{Hold, Outline};
use crate::noise::{DEVIATION, mix, smooth};
use crate::optics::{Band, Optics};
use crate::perform::Route;

/// Force at full pressure, in newtons. People writing and drawing on a screen pressed
/// with about 0.8 to 3.2.
const FULL_FORCE: f64 = 3.2;
/// Share of the track covered, for each part of it that the lead would touch if only
/// the lead gave way. Measured on printer paper; above 1 because the crumbs spread.
const SPREADS: f64 = 6.6;
/// What a lead may be made of, besides the pigments of paint.
#[derive(Clone, Copy)]
struct Part {
    /// In kilograms per cubic meter.
    density: f64,
    /// How much light it absorbs and scatters, for its volume, where graphite scatters 1.
    /// Fitted to the three leads whose blackness was measured: ordinary 8B gives back
    /// 4.8%, and matte 8B and 14B, with soot in them, 3.5% and 2.3%.
    absorbs: Band,
    scatters: Band,
    /// Share of light that it mirrors head on, from its optical constants.
    mirrors: f32,
}

/// Its constants are from Djurisic and Li, 1999.
const GRAPHITE: Part = Part {
    density: 2200.0,
    absorbs: [9.6, 9.6, 9.2],
    scatters: [1.0; 3],
    mirrors: 0.32,
};
const CLAY: Part = Part {
    density: 2600.0,
    absorbs: [0.0; 3],
    scatters: [0.25; 3],
    mirrors: 0.05,
};
/// Its optical constants are general knowledge, and not from our research notes.
const CARBON_BLACK: Part = Part {
    density: 1800.0,
    absorbs: [13.3; 3],
    scatters: [0.0; 3],
    mirrors: 0.16,
};
/// Wax, oil and any gum.
const WAX: Part = Part {
    density: 900.0,
    absorbs: [0.0; 3],
    scatters: [0.0; 3],
    mirrors: 0.04,
};
/// What paint absorbs and scatters per meter, where graphite would scatter 1. By eye, so that
/// ivory black is about as strong as the soot above.
const PAINT: f32 = 1.0e5;
/// A pigment of paint. Earths and white are heavier than clay and mirror about as it does.
/// General knowledge, and not from our research notes.
const MINERAL: (f64, f32) = (4000.0, 0.05);
/// How far flakes tilt where graphite covers all of the paper, as a root mean square
/// slope times the square root of 2. Fitted to what was measured of 8B strokes: 16 to 23
/// units of gloss at 60 degrees, and no more than 4.8% of the light from 45 degrees.
pub(crate) const FLAT: f32 = 0.175;
/// The same where it covers hardly any, and flakes cling to single fibers. By eye.
pub(crate) const LOOSE: f32 = 0.3;
/// Half the angle of the cone that a pencil is sharpened to, in radians. Derwent pencils
/// measured 27 degrees from side to side.
const CONE: f64 = 0.5 * 27.0 * std::f64::consts::PI / 180.0;
/// How much lighter a hand presses a pencil that lies on its side, as a share. By eye.
const LIGHTER: f64 = 0.3;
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

/// How far a crayon is leaned when it lies on its long edge, in radians. A hand can lean it
/// no further than this, and a real one would lie down flat.
const LAID: f64 = MOST_TILT * std::f64::consts::PI / 180.0;

/// A pencil, by its lead, or a crayon.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pencil {
    /// Hardness of the lead, in pascals.
    pub hardness: f64,
    /// Width of the worn point where it touches, in meters. Soft leads wear broader.
    pub point: f64,
    /// Thickness of the lead before it is sharpened, in meters. The cone that it is
    /// sharpened to can lie on the paper along its whole side. 0 for a crayon.
    #[serde(default)]
    pub core: f64,
    /// Length of the long edge of a crayon, in meters, which can lie on the paper. It is a
    /// square stick that is not sharpened. 0 for a pencil.
    #[serde(default)]
    pub edge: f64,
    /// What the lead is made of, which sets how black it is and how much it shines.
    pub lead: Lead,
}

/// What a lead is made of, in parts by weight.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lead {
    #[serde(default)]
    pub graphite: f64,
    pub clay: f64,
    #[serde(default)]
    pub carbon_black: f64,
    /// Wax, oil and any gum.
    pub wax: f64,
    /// Pigments of paint, by name.
    #[serde(default)]
    pub pigments: BTreeMap<String, f64>,
}

impl Lead {
    /// Whether there can be such a lead.
    pub(crate) fn holds(&self) -> bool {
        let own = [self.graphite, self.clay, self.carbon_black, self.wax];
        let colored = self.graphite + self.carbon_black + self.pigments.values().sum::<f64>();
        own.iter()
            .chain(self.pigments.values())
            .all(|&weight| weight >= 0.0)
            && colored > 0.0
    }

    /// Each part with its weight. Pigments that there are not are left out.
    fn parts(&self, pigments: &BTreeMap<String, Pigment>) -> Vec<(f64, Part)> {
        let own = [
            (self.graphite, GRAPHITE),
            (self.clay, CLAY),
            (self.carbon_black, CARBON_BLACK),
            (self.wax, WAX),
        ];
        let paints = self.pigments.iter().filter_map(|(name, &weight)| {
            let Optics { k, s } = pigments.get(name)?.optics();
            let (density, mirrors) = MINERAL;
            let part = Part {
                density,
                absorbs: k.map(|k| k / PAINT),
                scatters: s.map(|s| s / PAINT),
                mirrors,
            };
            Some((weight, part))
        });
        own.into_iter().chain(paints).collect()
    }

    /// Light that it gives back where it covers all of the paper (Kubelka and Munk).
    pub fn color(&self, pigments: &BTreeMap<String, Pigment>) -> Band {
        let parts = self.parts(pigments);
        std::array::from_fn(|band| {
            let (mut absorbs, mut scatters) = (0.0, 0.0);
            for (weight, part) in &parts {
                let volume = (weight / part.density) as f32;
                absorbs += volume * part.absorbs[band];
                scatters += volume * part.scatters[band];
            }
            let ratio = absorbs / scatters.max(f32::MIN_POSITIVE);
            // The same as `1 + ratio - sqrt(ratio² + 2 ratio)`, and exact for high ratios.
            1.0 / (1.0 + ratio + (ratio * ratio + 2.0 * ratio).sqrt())
        })
    }

    /// Share of light that it mirrors head on: each part shows at the surface by its
    /// volume.
    pub fn mirrors(&self, pigments: &BTreeMap<String, Pigment>) -> f32 {
        let (mut mirrors, mut all) = (0.0, 0.0);
        for (weight, part) in self.parts(pigments) {
            let volume = weight / part.density;
            mirrors += volume * f64::from(part.mirrors);
            all += volume;
        }
        (mirrors / all) as f32
    }

    /// Its color, and what it mirrors last.
    pub(crate) fn look(&self, pigments: &BTreeMap<String, Pigment>) -> [f32; 4] {
        let [r, g, b] = self.color(pigments);
        [r, g, b, self.mirrors(pigments)]
    }
}

impl Pencil {
    /// The part of the lead that touches, for a way of holding it. A lead wears flat where
    /// it is held, so this is a slice through its cone, as far up the cone as the slice
    /// that makes the worn point of an upright one.
    pub fn touches(&self, hold: &Hold) -> Outline {
        let radius = 0.5 * self.point;
        // The side of the cone lies on the paper from here on. A crayon is straight, and as
        // good as a cone without an angle.
        let (cone, tilt) = if self.is_crayon() {
            (0.0_f64, hold.tilt * FRAC_PI_2 / LAID)
        } else {
            (CONE, hold.tilt)
        };
        let tilt = tilt.min(FRAC_PI_2 - cone - 1.0e-3);
        if tilt <= 0.0 {
            return Outline::ellipse([radius; 2], 0.0);
        }
        let long =
            0.5 * radius * cone.cos() * (1.0 / (tilt + cone).cos() + 1.0 / (tilt - cone).cos());
        let side = 0.5 * self.side();
        let long = long.min(side.max(radius));
        let narrow = (1.0 - (tilt.sin() / cone.cos()).powi(2)).max(0.0).sqrt();
        // A worn lead is flat along its side too, at least as wide as its point.
        let across = (long * narrow).max(radius);
        if self.is_crayon() {
            return Outline::bar([long, across], hold.toward);
        }
        Outline::ellipse([long, across], hold.toward)
    }

    /// Whether it is a crayon, and not a pencil.
    pub fn is_crayon(&self) -> bool {
        self.edge > 0.0
    }

    /// Length of the side that it can lie on, in meters: that of its cone, or an edge.
    pub fn side(&self) -> f64 {
        if self.is_crayon() {
            return self.edge;
        }
        0.5 * self.core / CONE.sin()
    }

    /// Share of a fresh track that one pass covers, at a pressure from 0 to 1.
    ///
    /// For an upright point that was measured. Of a leaning one more lead touches, and more
    /// comes off: as much from each part of it, but for the lighter hand.
    pub fn covers(&self, pressure: f64, touches: &Outline) -> f64 {
        let radius = 0.5 * self.point;
        let upright = SPREADS * self.bears(pressure) / self.hardness;
        // A spot is rubbed for as long as the lead is the way it goes.
        let rubbed = touches.area() / (touches.across * radius);
        (upright * rubbed * self.eased(touches)).min(MOST)
    }

    /// Mean pressure beneath an upright point, in pascals.
    fn bears(&self, pressure: f64) -> f64 {
        let radius = 0.5 * self.point;
        pressure * FULL_FORCE / (std::f64::consts::PI * radius * radius)
    }

    /// How hard a hand presses the lead for a way of holding it, as a share of how it
    /// presses an upright one.
    fn eased(&self, touches: &Outline) -> f64 {
        let radius = 0.5 * self.point;
        let lies = (touches.farthest() - radius) / (0.5 * self.side() - radius);
        1.0 - LIGHTER * lies.clamp(0.0, 1.0)
    }

    /// How a track looks over a color, where a share of it is covered by lead of a color.
    pub fn shade(covers: f64, lead: Band, beneath: Band) -> Band {
        seen(covers as f32, lead, beneath)
    }
}

/// The graphite on a surface.
pub(crate) struct Layer {
    /// Share of each cell covered by graphite.
    pub covered: Vec<f32>,
    /// Color of the lead that lies there, and the share of light that it mirrors.
    pub lead: Vec<[f32; 4]>,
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
            lead: vec![[0.0; 4]; cells],
            dented: vec![0.0; cells],
            passes: vec![(f32::NEG_INFINITY, 0.0); cells],
            gone: 0.0,
            gives: Gives::new(surface, fine.max(FINEST)),
        }
    }
}

impl Canvas {
    /// Draws a mark, by hand or along a ruler, with lead of a color that mirrors a share of
    /// light.
    pub(crate) fn draw(&mut self, mark: &Mark, pencil: &Pencil, look: [f32; 4], seed: u64) {
        // Smooth noise along the way, a different one for each `of`.
        let strays = |of: i64, (far, length): (f64, f64), at: f64| {
            (smooth(mix(seed, of), at / length, 0.5) - 0.5) * far / DEVIATION
        };
        let hold = |position: f64, heading| {
            let held = Hold::at(mark.lean.as_ref(), None, position, heading);
            pencil.touches(&held)
        };
        let free = if mark.ruled { 0.0 } else { 1.0 };
        let route = Route::new(mark, self.cell);
        // A broad point needs no finer steps than a small part of it.
        let step = (0.5 * self.cell).max(0.05 * pencil.point);
        let steps = (route.length / step).ceil().max(1.0);
        let step = route.length / steps;
        let mut touched = Vec::new();
        let now = mark.start as f32;
        // Far enough from the mark before to be another pass.
        self.graphite().gone += 2.0 * pencil.point.max(pencil.side());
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
                let touches = hold(position, heading);
                let radius = 0.5 * pencil.point;
                let [left, right] = [3, 4].map(|side| radius * strays(side, CRUMBLES, traveled));
                let at = at + aside * (free * drift + 0.5 * (right - left));
                let rim = touches.grown(0.5 * (left + right));
                self.under_point(at, heading, &rim, now, &mut touched);
                self.rub(pencil, look, pressure, &touches, step, &mut touched);
            }
        }
    }

    /// Finds the cells beneath the point that graphite can hold to, which wet paint is
    /// not.
    fn under_point(
        &mut self,
        at: Point,
        heading: Vec2,
        rim: &Outline,
        now: f32,
        touched: &mut Vec<Touched>,
    ) {
        let cell = self.cell;
        let (x, y) = (at.x, at.y);
        let span = |middle: f64, half: f64, cells: usize| {
            let from = ((middle - half) / cell - 1.0).max(0.0) as usize;
            let to = ((middle + half) / cell + 1.0).clamp(0.0, cells as f64) as usize;
            from..to
        };
        // A cell reaches a little past its middle.
        let (tall, lies) = rim.grown(cell).rows(heading);
        touched.clear();
        for row in span(y, tall, self.rows) {
            let (right, half) = lies((row as f64 + 0.5) * cell - y);
            for column in span(x + right, half, self.columns) {
                let (dx, dy) = (
                    (column as f64 + 0.5) * self.cell - x,
                    (row as f64 + 0.5) * self.cell - y,
                );
                let (out, deep) = rim.within(
                    dx * heading.x + dy * heading.y,
                    dy * heading.x - dx * heading.y,
                );
                let inside = (deep / self.cell + 0.5).clamp(0.0, 1.0);
                let at = row * self.columns + column;
                if inside > 0.0 && self.close(at, now) {
                    let out = out.min(1.0);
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

    /// Rubs lead off on the cells beneath the point, and presses them down, on a step of
    /// the way, in meters, or for a dot.
    fn rub(
        &mut self,
        pencil: &Pencil,
        look: [f32; 4],
        pressure: f64,
        touches: &Outline,
        step: f64,
        touched: &mut [Touched],
    ) {
        // Each part of a leaning lead meets the paper as hard as an upright point does, but
        // for the lighter hand. Only the whole force dents it, and that is spread out.
        let radius = 0.5 * pencil.point;
        let spread = touches.area() / (radius * radius);
        let mean = pencil.eased(touches) * pencil.bears(pressure);
        rest(touched, mean, &self.graphite().gives);
        // The part of a pass that this is, by the mean length of the contact along the way
        // it goes. A dot is one pass.
        let along = 0.5 * std::f64::consts::PI * touches.area() / touches.across;
        let part = if step > 0.0 { step / along } else { 1.0 };
        let pass = 3.0 * touches.along;
        // Lead comes off by how hard each spot is pressed.
        shed(touched, pencil.covers(pressure, touches));
        for cell in touched.iter() {
            let bare = self.thickness(cell.at) <= 0.0;
            let layer = self.graphite();
            let covered = &mut layer.covered[cell.at];
            let gone = layer.gone as f32;
            let (began, before) = &mut layer.passes[cell.at];
            if gone - *began > pass as f32 {
                (*began, *before) = (gone, *covered);
            }
            // Within a pass, touch adds up. One pass lands on another by chance.
            let rubbed = (cell.sheds * part * cell.inside) as f32;
            *covered = (*covered + (1.0 - *before) * rubbed).min(1.0);
            if rubbed > 0.0 {
                // It hides the lead that it lands on.
                let share = (rubbed / *covered).min(1.0);
                for (old, new) in layer.lead[cell.at].iter_mut().zip(look) {
                    *old += (new - *old) * share;
                }
            }
            if !bare {
                continue;
            }
            let before = layer.dented[cell.at];
            let dent = self.surface.dent(cell.bears / spread) as f32;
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

/// How closely it is worked out how far the point goes down, in meters.
const CLOSE: f64 = 1.0e-9;

/// Presses the point down until the surface beneath it pushes back with a mean
/// pressure. Each spot gives way on its own.
fn rest(touched: &mut [Touched], mean: f64, gives: &Gives) {
    let wanted: f64 = mean * touched.iter().map(|cell| cell.inside).sum::<f64>();
    let heights = || touched.iter().map(|cell| cell.height);
    let reach = gives.step * ENTRIES as f64;
    let mut low = heights().fold(f64::INFINITY, f64::min) - reach;
    let mut high = heights().fold(f64::NEG_INFINITY, f64::max) - gives.first;
    // What the surface pushes back too much and too little, as a root, which is closer to a
    // straight line.
    let over = |level: f64| {
        let met: f64 = touched
            .iter()
            .map(|cell| cell.inside * gives.bears(cell.height - level, cell.dented))
            .sum();
        met.sqrt() - wanted.sqrt()
    };
    let (mut much, mut little) = (None, None);
    let mut last = 0.0;
    for _ in 0..16 {
        let level = match (much, little) {
            // Where a line between the two meets it, or the middle if they are far apart.
            (Some(much), Some(little)) => low + (high - low) * much / (much - little),
            _ => 0.5 * (low + high),
        };
        let met = over(level);
        if met > 0.0 {
            (low, much) = (level, Some(met));
            // An end that stays put twice counts for less, or it would hold the line back.
            if last > 0.0 {
                little = little.map(|little: f64| 0.5 * little);
            }
        } else {
            (high, little) = (level, Some(met));
            if last < 0.0 {
                much = much.map(|much: f64| 0.5 * much);
            }
        }
        last = met;
        if met.abs() < 1.0e-4 * wanted.sqrt() || high - low < CLOSE {
            high = level;
            break;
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
pub(crate) fn seen(covered: f32, lead: Band, beneath: Band) -> Band {
    std::array::from_fn(|band| {
        let bare = beneath[band].sqrt();
        let root = bare + (lead[band].sqrt() - bare) * covered;
        root * root
    })
}
