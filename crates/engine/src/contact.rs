//! Contact: where the tool touches, and how hard.
//!
//! Crude on purpose. The footprint is a disc, or a rectangle for a flat tool,
//! that widens with pressure, with the hairs in bundles and grooves between them in
//! uneven clumps. A tool that is only set down leaves the print of its
//! tip, and the hairs draw lines as it travels. The deformation table replaces it.

use rayon::prelude::*;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use bottega_score::{Angle, Lean, Mark};
use kurbo::Vec2;

use crate::bundle::Bundles;
use crate::config::{Shape, Tool};
use crate::noise::{ease, mix, smooth};

/// Distance along the stroke over which a groove changes, in meters. By eye.
const GROOVE_LENGTH: f64 = 0.03;
/// Width of a clump of hairs, in grooves. By eye.
const CLUMP: f64 = 5.0;
/// Farthest a clump moves its grooves sideways, in grooves. By eye.
const DRIFT: f64 = 2.5;
/// Share of a groove's depth that is lost where hairs lie closest. By eye.
const UNEVENNESS: f64 = 0.7;
/// Part of a flat tool's contact over which its front and back fade out. By eye.
pub const FRONT: f64 = 0.15;
/// Length of a flat tool's contact as a fraction of its width. By eye.
const FLAT_LENGTH: f64 = 0.25;

/// Half the length of the contact of a brush that lies on its side, against the length of its
/// hairs, and the most it can be against the width of the brush. By eye.
const LIES: f64 = 0.35;
const LONGEST_LYING: f64 = 1.5;
/// Width of a round brush that lies on its side, against its width upright, and of a flat
/// one leaned onto its corner. By eye.
const THINS: f64 = 0.7;
const CORNER: f64 = 0.35;
/// How much smoother hairs run that trail behind the handle, and how much rougher those that
/// are pushed ahead of it, as a share of their grooves and raggedness. By eye.
const ROUGHS: f64 = 0.5;

/// Size of a spot in the print of the tip, in grooves. By eye.
const SPOT: f64 = 1.5;
/// Depth of those spots against that of the grooves. By eye.
const SPOT_DEPTH: f64 = 0.5;
/// Distance along the stroke over which its sides waver, in meters. By eye.
const WAVER_LENGTH: f64 = 0.012;
/// How far the sides waver against how far the tips of the hairs differ. By eye.
const WAVER: f64 = 0.35;
/// How uneven the outline of a dab is against the tips of the hairs. By eye.
const BLOT: f64 = 0.25;
/// How far single hairs stick out of it, against the same, for a round and for a
/// flat tool. By eye.
const FRINGE: [f64; 2] = [0.3, 0.6];
/// How many lobes that outline has, roughly. By eye.
const BLOT_LOBES: f64 = 2.2;
/// Distance along the stroke over which a gap between hairs opens or closes, in
/// meters. By eye.
const GAP_LENGTH: f64 = 0.02;
/// Farthest a bundle strays sideways along a stroke, in grooves. By eye.
const WANDER: f64 = 0.8;

/// Distance from a furrow to where its paint goes, in grooves. By eye.
const ASIDE: f64 = 0.4;
/// Width of the ridges beside the contact, in meters, and the most it can be against half the
/// width of the contact. By eye.
const RIM: f64 = 0.0007;
const SLIMMEST: f64 = 0.15;
/// Distance along the stroke over which more or less spills, in meters, and how much that
/// varies. By eye.
const SPILLS: (f64, f64) = (0.005, 0.8);

/// Distance from the ends of a stroke over which the ridges at its sides rise, against half
/// the length of the contact. By eye.
const FADES: f64 = 0.7;

/// Size of the peaks that the tufts of a tool pull up as it is lifted off a dab, in
/// meters, and how much higher than the rest they stand, as a share of the paint there.
/// By eye.
const PEAKS: (f64, f64) = (0.0009, 0.9);
/// How much more of what a dab squeezes out goes one way than another. By eye.
const LOPSIDED: f64 = 0.95;
/// Width of the rim around a dab, in meters: outside the hairs and under them, where it
/// takes up no more than a quarter of the way to the middle. By eye, Julia's.
const SWELLS: (f64, f64) = (0.0002, 0.0009);

/// Width of a part of the tool whose hairs stray together, against its whole
/// width. By eye.
const STRAY_WIDTH: f64 = 0.25;
/// Farthest hairs stray sideways along a stroke, against the width of the tool, so
/// that paint they carry crosses an edge they follow. By eye; twice as far creased
/// the paint.
const STRAY: f64 = 0.05;

/// Most bundles of hairs that a tool can have.
pub const LANES: usize = 32;

/// Parts of the contact from front to back whose hairs carry paint of their own, so
/// that it is only ever laid farther on than where it was lifted.
pub const SECTIONS: usize = 8;

/// The tool at one point of its path.
pub struct Pose {
    /// Where it touches, in meters.
    pub at: kurbo::Point,
    /// Unit vector along the direction of travel.
    pub heading: kurbo::Vec2,
    /// From 0 to 1.
    pub pressure: f64,
    pub hold: Hold,
    /// Distance traveled since the mark began, in meters.
    pub traveled: f64,
    /// Distance to the end of the mark, in meters.
    pub remaining: f64,
    /// Distance to the next press, in meters.
    pub step: f64,
    /// Here and there, where the path is and the way it goes, evened out around corners.
    pub way: [(kurbo::Point, kurbo::Vec2); 2],
    /// How much of a dab there is in the mark: 1 if it goes nowhere, and 0 if it goes
    /// farther than the contact is long.
    pub short: f64,
    /// Whether the mark goes anywhere or is a dab.
    pub drags: bool,
    /// Whether this is the first press of the mark, and whether it is the last.
    pub ends: [bool; 2],
}

/// A cell under the tool.
pub struct Cell {
    pub column: i64,
    pub row: i64,
    /// Its share of the paint where the hairs touch fully.
    pub share: f64,
    pub bundle: usize,
    /// Which of the contact's parts it is in, from the back.
    pub section: usize,
    /// How far forward it lies, from -1 at the back of the contact to 1 at the front.
    pub forward: f64,
    /// The bundle beside that one, and the share of the paint that is its.
    pub beside: (usize, f64),
    /// Place along the stroke and across it, in meters.
    pub place: (f64, f64),
    /// How fully the hairs touch, above 0 and up to 1.
    pub touch: f64,
    /// How much of the paint here hairs cut away as they leave it, from 0 to 1, and the
    /// place where it goes, in meters.
    pub furrow: f64,
    pub heaped: kurbo::Point,
    /// Share of what is squeezed out from here that goes to the sides, and not along the
    /// path.
    pub sideways: f64,
}

/// Whole rows of cells under the tool, which a processor core can work on by itself.
#[derive(Default)]
pub struct Strip {
    /// Its first row.
    pub from: i64,
    pub cells: Vec<Cell>,
}

/// Cells in a strip, near enough. Smaller contacts are not worth sharing out.
const STRIP: i64 = 4096;

/// Does some work for each item, on several cores if there is more than one. The results
/// come in order, so that they never depend on how many cores there are.
pub fn each<T: Send, R: Send>(items: Vec<T>, work: impl Fn(T) -> R + Sync + Send) -> Vec<R> {
    if items.len() > 1 {
        items.into_par_iter().map(work).collect()
    } else {
        items.into_iter().map(work).collect()
    }
}

/// Share of the paint each cell under the tool receives.
#[derive(Default)]
pub struct Footprint {
    /// The cells it touches, row by row. They may lie outside the canvas.
    pub strips: Vec<Strip>,
    /// Sum of the shares if every bundle touched.
    pub total: f64,
    /// From 0 where the tool is only set down to 1 once its hairs draw lines.
    pub lined: f64,
    /// Cells just outside the contact, by the first and the last of its bundles, and the
    /// part of what goes there that each receives. Those come to more or less than 1, as
    /// more or less does.
    pub rims: [Vec<(i64, i64, f64)>; 2],
    /// How fully a heap of pushed paint has built up, from 0 to 1. It is none where the tool
    /// sets off or stops.
    pub heaped: f64,
    /// Cells around a tool that is only set down, and the part of what it squeezes out
    /// that each receives. For one that moves on, those behind its first press and those
    /// ahead of its last.
    pub rings: [Vec<(i64, i64, f64)>; 2],
}

/// Places that stand for the outline of a round contact.
const ROUND: usize = 32;

/// How a tool is held at one place of a mark, in radians against the direction of travel.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Hold {
    /// How far the handle leans from upright.
    pub tilt: f64,
    /// The way it leans: 0 the way the tool goes.
    pub toward: f64,
    /// How far the edge of a flat tool is turned from lying across the path.
    pub turned: f64,
}

impl Hold {
    /// At a position from 0 to 1 along a mark that heads some way there, where the handle
    /// may lean and the edge of a flat tool may be held at an angle.
    pub fn at(lean: Option<&Lean>, angle: Option<&Angle>, position: f64, heading: Vec2) -> Self {
        let way = heading.atan2();
        let (tilt, toward) = lean.map_or((0.0, way), |lean| {
            let (tilt, toward) = lean.at(position);
            (tilt.to_radians(), toward.to_radians())
        });
        let turned = angle.map_or(0.0, |angle| {
            angle.at(position).to_radians() - way - FRAC_PI_2
        });
        Self {
            tilt,
            toward: toward - way,
            turned,
        }
    }

    /// From 1 where the handle leads and the hairs trail, to -1 where they are pushed.
    fn pulls(&self) -> f64 {
        self.tilt.sin() * self.toward.cos()
    }
}

/// The outline of the contact: an ellipse, a rectangle for a flat tool, or a bar with round
/// ends for a crayon.
#[derive(Debug, Clone, Copy)]
pub struct Outline {
    /// Half its size along its own two axes, in meters. The second is the edge of a flat tool.
    half: [f64; 2],
    /// Half the length of the straight part of a bar, along the first axis, in meters. It is an
    /// ellipse pulled apart by this much. 0 for the other outlines.
    straight: f64,
    /// Cosine and sine of the turn from the direction of travel to the first axis.
    turned: (f64, f64),
    /// Half of how far it reaches along the direction of travel and across it, in meters.
    pub along: f64,
    pub across: f64,
    shape: Shape,
}

impl Outline {
    /// Where the hairs of a leaning tool lie on their side, the contact is longer the way it
    /// leans, by the length of the hairs, and narrower.
    pub fn new(tool: &Tool, pressure: f64, hold: &Hold) -> Self {
        let radius = 0.5 * tool.width * spread(tool, pressure);
        let lying = lying(tool) * spread(tool, pressure);
        // Hardly any of their length touches until the handle leans well over.
        let leans = hold.tilt.sin().powi(2);
        let toward = |from: f64, to: f64, share: f64| from + (to - from) * share;
        let (half, turned) = match tool.shape {
            Shape::Round => {
                let long = toward(radius, lying.max(radius), leans);
                ([long, toward(radius, THINS * radius, leans)], hold.toward)
            }
            Shape::Flat => {
                // Over on its face, or onto a corner.
                let (corner, face) = (hold.toward - hold.turned).sin_cos();
                let (corner, face) = (leans * corner.abs(), leans * face.abs());
                let thick = FLAT_LENGTH * radius;
                let long = toward(thick, lying.max(thick), face);
                ([long, toward(radius, CORNER * radius, corner)], hold.turned)
            }
        };
        // An upright round tool is the same from every side.
        let turned = if half[0] == half[1] { 0.0 } else { turned };
        let (sin, cos) = turned.sin_cos();
        let [a, b] = half;
        let (along, across) = match tool.shape {
            _ if turned == 0.0 => (a, b),
            Shape::Round => ((a * cos).hypot(b * sin), (a * sin).hypot(b * cos)),
            Shape::Flat => (
                (a * cos).abs() + (b * sin).abs(),
                (a * sin).abs() + (b * cos).abs(),
            ),
        };
        Self {
            half,
            straight: 0.0,
            turned: (cos, sin),
            along,
            across,
            shape: tool.shape,
        }
    }

    /// An ellipse, by half its size the way it points and across that, in meters. It points
    /// `toward`, in radians from the direction of travel.
    pub(crate) fn ellipse([a, b]: [f64; 2], toward: f64) -> Self {
        // A circle is the same from every side.
        let (sin, cos) = if a == b { (0.0, 1.0) } else { toward.sin_cos() };
        Self {
            half: [a, b],
            straight: 0.0,
            turned: (cos, sin),
            along: (a * cos).hypot(b * sin),
            across: (a * sin).hypot(b * cos),
            shape: Shape::Round,
        }
    }

    /// A bar with round ends, given as an ellipse is. It is longer than it is broad.
    pub(crate) fn bar([a, b]: [f64; 2], toward: f64) -> Self {
        let straight = (a - b).max(0.0);
        let round = Self::ellipse([b, b], 0.0);
        if straight == 0.0 {
            return round;
        }
        let (sin, cos) = toward.sin_cos();
        Self {
            half: [a, b],
            straight,
            turned: (cos, sin),
            along: b + straight * cos.abs(),
            across: b + straight * sin.abs(),
            ..round
        }
    }

    /// Half the size of the round part, along the two axes, in meters.
    fn round(&self) -> [f64; 2] {
        [self.half[0] - self.straight, self.half[1]]
    }

    /// Its area over that of a circle with a radius of one, in square meters. Of an ellipse,
    /// half its size one way times half its size the other.
    pub(crate) fn area(&self) -> f64 {
        let [a, b] = self.round();
        a * b + 4.0 * self.straight * b / PI
    }

    /// The same outline with its rim farther out all around, in meters, or farther in.
    pub(crate) fn grown(&self, by: f64) -> Self {
        let [a, b] = self.round().map(|half| (half + by).max(0.1 * half));
        let half = [a + self.straight, b];
        Self { half, ..*self }
    }

    /// How far out a place lies in an ellipse or a bar, given from its middle along and across the
    /// direction of travel: 0 in the middle and 1 at the rim. Then how far it is inside the rim, in
    /// meters.
    pub(crate) fn within(&self, along: f64, aside: f64) -> (f64, f64) {
        let ([a, b], (cos, sin)) = (self.round(), self.turned);
        let (u, v) = (along * cos + aside * sin, aside * cos - along * sin);
        // Beside the straight part of a bar only the distance from its middle line counts.
        let u = (u.abs() - self.straight).max(0.0);
        let out = (u / a).hypot(v / b);
        if out <= 0.0 {
            return (0.0, a.min(b));
        }
        let steep = (u / (a * a)).hypot(v / (b * b)) / out;
        (out, (1.0 - out) / steep)
    }

    /// How far an ellipse or a bar reaches up and down the canvas from its middle, in meters, for a
    /// tool that heads some way. Then where it lies at a place down from its middle: how far
    /// right of that, and how far to either side at most.
    pub(crate) fn rows(&self, heading: Vec2) -> (f64, impl Fn(f64) -> (f64, f64) + use<>) {
        let ([a, b], (cos, sin)) = (self.round(), self.turned);
        let straight = self.straight;
        // The way it points on the canvas.
        let way = Vec2::new(
            heading.x * cos - heading.y * sin,
            heading.y * cos + heading.x * sin,
        );
        let tall = (way.x * b).hypot(way.y * a);
        let slant = way.x * way.y * (a * a - b * b) / (tall * tall);
        let at = move |down: f64| {
            if straight > 0.0 {
                // The round parts that reach this row are those within `tall` of it.
                let reaches = |by: f64| (by / way.y).clamp(-straight, straight);
                let [one, other] = if way.y.abs() < 1e-9 {
                    [-straight, straight]
                } else {
                    [reaches(down - tall), reaches(down + tall)]
                };
                let middle = 0.5 * (one + other) * way.x;
                return (middle, 0.5 * (other - one).abs() * way.x.abs() + a.max(b));
            }
            let share = (1.0 - (down / tall).powi(2)).max(0.0).sqrt();
            (down * slant, a * b / tall * share)
        };
        (tall + straight * way.y.abs(), at)
    }

    /// Farthest it reaches from its middle, in meters.
    pub(crate) fn farthest(&self) -> f64 {
        match self.shape {
            Shape::Round => self.half[0].max(self.half[1]),
            Shape::Flat => self.half[1].hypot(self.half[0]),
        }
    }

    /// Places around it, in meters from its middle on the canvas, for a tool that heads
    /// some way. Joined up, they enclose it closely.
    pub fn places(&self, heading: Vec2) -> Vec<Vec2> {
        let [a, b] = self.half;
        let round = self.round()[0];
        let own: Vec<(f64, f64)> = match self.shape {
            Shape::Round => (0..ROUND)
                .map(|index| {
                    let (sin, cos) = (TAU * index as f64 / ROUND as f64).sin_cos();
                    (round * cos + self.straight * cos.signum(), b * sin)
                })
                .collect(),
            Shape::Flat => vec![(a, b), (-a, b), (-a, -b), (a, -b)],
        };
        let (cos, sin) = self.turned;
        let sideways = Vec2::new(-heading.y, heading.x);
        own.into_iter()
            .map(|(u, v)| heading * (u * cos - v * sin) + sideways * (u * sin + v * cos))
            .collect()
    }

    /// Half the shorter way across it, in meters.
    pub fn narrowest(&self) -> f64 {
        self.half[0].min(self.half[1])
    }

    /// A place ahead of the middle and aside from it, along its own axes.
    fn own(&self, ahead: f64, aside: f64) -> (f64, f64) {
        let (cos, sin) = self.turned;
        if sin == 0.0 {
            return (ahead * cos, aside * cos);
        }
        (ahead * cos + aside * sin, aside * cos - ahead * sin)
    }

    /// Where the middle of the contact lies along the path at a place aside from it, and half
    /// its length there, in meters.
    fn length(&self, aside: f64) -> (f64, f64) {
        let (cos, sin) = self.turned;
        let [a, b] = self.half;
        match self.shape {
            Shape::Round => {
                let slant = if sin == 0.0 {
                    0.0
                } else {
                    (a * a - b * b) * sin * cos / (self.across * self.across)
                };
                let half = (self.across * self.across - aside * aside).max(0.0).sqrt();
                let half = half * (a * b / (self.across * self.across));
                let most = if sin == 0.0 { a } else { a * b / self.across };
                // At the sides the parts would be shorter than the way between presses,
                // and the paint laid in beads.
                (aside * slant, half.max(0.5 * most))
            }
            Shape::Flat if sin == 0.0 => (0.0, a),
            Shape::Flat => {
                // Between the two sides of the rectangle and between its two ends.
                let within = |middle: f64, half: f64, by: f64| {
                    if by.abs() < 1e-9 {
                        (f64::NEG_INFINITY, f64::INFINITY)
                    } else {
                        (middle / by - half / by.abs(), middle / by + half / by.abs())
                    }
                };
                let sides = within(-aside * sin, a, cos);
                let ends = within(aside * cos, b, sin);
                let (from, to) = (sides.0.max(ends.0), sides.1.min(ends.1));
                let most = (a / cos.abs()).min(b / sin.abs());
                (0.5 * (from + to), (0.5 * (to - from)).max(0.5 * most))
            }
        }
    }
}

/// Width of the track an upright tool leaves at a given pressure, in meters.
pub fn track_width(tool: &Tool, pressure: f64) -> f64 {
    2.0 * Outline::new(tool, pressure, &Hold::default()).across
}

/// How far the contact of an upright tool reaches along the direction of travel, in meters.
pub fn contact_length(tool: &Tool, pressure: f64) -> f64 {
    2.0 * Outline::new(tool, pressure, &Hold::default()).along
}

/// Half the length of the contact where the hairs lie on their side, pressed fully, in
/// meters. Long thin brushes bend before they lie down whole.
fn lying(tool: &Tool) -> f64 {
    (LIES * tool.hair_length).min(LONGEST_LYING * tool.width)
}

/// Farthest the contact ever reaches from its middle along a mark, in meters.
pub fn farthest(tool: &Tool, mark: &Mark) -> f64 {
    let longest = 1.0 + tool.ragged;
    let lying = if mark.lean.is_some() {
        lying(tool)
    } else {
        0.0
    };
    match tool.shape {
        Shape::Round => (0.5 * tool.width).max(lying) * longest,
        Shape::Flat => {
            let thick = FLAT_LENGTH.max(lying / (0.5 * tool.width));
            0.5 * tool.width * longest * thick.hypot(1.0)
        }
    }
}

/// Width of the contact as a fraction of its full width.
///
/// On real brushes the stained area grows in step with how deep they are
/// pressed (`research/brush.md`, 8.7). A round contact stays round, so its width
/// grows with the square root. A flat one hardly narrows.
pub fn spread(tool: &Tool, pressure: f64) -> f64 {
    let grown = match tool.shape {
        Shape::Round => pressure.sqrt(),
        Shape::Flat => pressure,
    };
    tool.light_touch + (1.0 - tool.light_touch) * grown
}

/// How fully the tool touches at a distance from its middle, where 1 is its edge.
pub fn fade(distance: f64, edge: f64) -> f64 {
    ease(((1.0 - distance) / edge).clamp(0.0, 1.0))
}

/// The four cells around a place, and the part of what lands there that is each one's.
pub fn around(place: kurbo::Point, cell: f64) -> [(i64, i64, f64); 4] {
    let (x, y) = (place.x / cell - 0.5, place.y / cell - 0.5);
    let (right, down) = (x - x.floor(), y - y.floor());
    let (x, y) = (x.floor() as i64, y.floor() as i64);
    [
        (x, y, (1.0 - right) * (1.0 - down)),
        (x + 1, y, right * (1.0 - down)),
        (x, y + 1, (1.0 - right) * down),
        (x + 1, y + 1, right * down),
    ]
}

/// The hairs at one place across the tool.
struct Hairs {
    /// How much longer or shorter than the mean they are behind and ahead, from
    /// 1 to -1.
    tips: [f64; 2],
    /// Their place in the bundle, from longest at 0 to shortest at 1.
    hair: f64,
}

/// Presses the tool down and fills `footprint` with what it touches.
pub fn press(
    tool: &Tool,
    bundles: &Bundles,
    pose: &Pose,
    cell: f64,
    seed: u64,
    footprint: &mut Footprint,
) {
    // A dab has one ring, all around.
    let rings = if pose.drags { pose.ends } else { [true, false] };
    let rung = rings.contains(&true);
    let outline = Outline::new(tool, pose.pressure, &pose.hold);
    let (radius, half_length) = (outline.across, outline.along);
    // How far the hairs spread, against the tool's full width.
    let spread = radius / (0.5 * tool.width);
    let rough = 1.0 - ROUGHS * pose.hold.pulls();
    let (ragged, groove_depth) = (tool.ragged * rough, (tool.groove_depth * rough).min(1.0));
    let clumps = mix(seed, 1);
    let strays = mix(seed, 8);
    let center = |v: f64| (v / cell).floor() as i64;
    let lined = ease((0.5 * pose.traveled / half_length).min(1.0));
    footprint.lined = lined;
    let print = mix(seed, 2);
    let outside = if rung { SWELLS.0 } else { 0.0 };
    let reach = ((outline.farthest() * (1.0 + ragged) + outside) / cell).ceil() as i64;
    let sides_at = |traveled: f64| {
        [3, 4].map(|k| {
            let wave = |k: i64, length: f64| smooth(mix(seed, k), traveled / length, 0.5) - 0.5;
            1.3 * wave(k, WAVER_LENGTH) + 0.7 * wave(k + 10, WAVER_LENGTH / 5.0)
        })
    };
    let sides = sides_at(pose.traveled);
    let next_sides = sides_at(pose.traveled + pose.step);
    // What depends only on the place across the tool, worked out once a press.
    let finest = 0.5 * cell;
    let fringe = FRINGE[usize::from(tool.shape == Shape::Flat)];
    // To the corners of the square that is looked at below.
    let most = 3 * reach + 4;
    let hairs: Vec<Hairs> = (-most..=most)
        .map(|k| {
            let hair = k as f64 * finest / spread / tool.groove_spacing;
            let drift = pose.traveled / GAP_LENGTH;
            let tip = |end: u64| {
                let tuft = smooth(end, hair / CLUMP, drift);
                0.9 * tuft + 1.1 * smooth(mix(end, 1), 1.6 * hair, drift) - 1.0
            };
            Hairs {
                tips: [tip(mix(seed, 5)), tip(mix(seed, 6))],
                hair: smooth(print, hair, drift),
            }
        })
        .collect();
    let (column, row) = (center(pose.at.x), center(pose.at.y));
    let side = 2 * reach + 1;
    let count = (side * side / STRIP).clamp(1, side);
    footprint.strips.resize_with(count as usize, Strip::default);
    let strips = footprint.strips.iter_mut().zip(0..).collect();
    let fill = |(strip, k): (&mut Strip, i64)| {
        let [from, to] = [k, k + 1].map(|k| row - reach + side * k / count);
        strip.from = from;
        strip.cells.clear();
        let (mut total, mut found) = (0.0, [Vec::new(), Vec::new()]);
        for y in from..to {
            for x in column - reach..=column + reach {
                let offset =
                    kurbo::Point::new((x as f64 + 0.5) * cell, (y as f64 + 0.5) * cell) - pose.at;
                let (ahead, aside) = (pose.heading.dot(offset), pose.heading.cross(offset));
                let hairs = &hairs[((aside / finest).round() as i64 + most) as usize];
                // Tips differ in length, in tufts and hair by hair, so neither end of
                // the contact is a clean curve, nor are its sides quite straight. A
                // tool only set down leaves an uneven blot.
                let (ahead_of, aside_of) = if ragged > 0.0 {
                    let blot = if lined < 1.0 {
                        let out = BLOT_LOBES * offset / offset.hypot().max(cell);
                        BLOT * (2.0 * smooth(mix(seed, 7), out.x, out.y) - 1.0)
                    } else {
                        0.0
                    };
                    let of = |dab: f64, line: f64| 1.0 + ragged * (dab + (line - dab) * lined);
                    let tip = hairs.tips[usize::from(ahead < 0.0)];
                    (
                        of(blot + fringe * tip, tip),
                        of(blot, WAVER * sides[usize::from(aside < 0.0)]),
                    )
                } else {
                    (1.0, 1.0)
                };
                // In the tool's own axes.
                let [a, b] = outline.half;
                let (long, wide) = outline.own(ahead / ahead_of, aside / aside_of);
                let edge = match tool.shape {
                    Shape::Round => fade(long.hypot(wide * (a / b)) / a, tool.edge),
                    Shape::Flat => {
                        let across = wide.abs() / b;
                        let along = long.abs() / a;
                        fade(across, tool.edge) * fade(along, FRONT)
                    }
                };
                let end = usize::from(pose.drags && ahead > 0.0);
                if rings[end] {
                    // How far outside the hairs it lies, where they touch half as firmly as in
                    // the middle.
                    let out = match tool.shape {
                        Shape::Round => {
                            (long.hypot(wide * (a / b)) - a * (1.0 - 0.5 * tool.edge))
                                * (b / a).min(1.0)
                        }
                        Shape::Flat => (wide.abs() - b * (1.0 - 0.5 * tool.edge))
                            .max(long.abs() - a * (1.0 - 0.5 * FRONT)),
                    };
                    let high = if out > 0.0 {
                        1.0 - out / SWELLS.0
                    } else {
                        (1.0 + out / SWELLS.1.min(0.25 * outline.narrowest()))
                            .max(0.0)
                            .powi(2)
                    };
                    if high > 0.0 {
                        let way = BLOT_LOBES * offset / offset.hypot().max(cell);
                        let uneven = 0.7 * smooth(mix(seed, 22), way.x, way.y)
                            + 0.3 * smooth(mix(seed, 24), 3.0 * way.x, 3.0 * way.y);
                        let uneven = (3.0 * uneven - 1.5).clamp(-1.0, 1.0);
                        let part = high * (1.0 + LOPSIDED * uneven);
                        found[end].push((x, y, part));
                    }
                }
                if edge <= 0.0 {
                    continue;
                }
                // Hairs spread with the tool, so a groove belongs to a place on the
                // tool and not to a distance from its middle.
                let across = aside / spread / tool.groove_spacing;
                let along = (pose.traveled + ahead) / GROOVE_LENGTH;
                // Hairs clump, so grooves drift sideways, lie closer or wider, and
                // parts of the track are almost smooth.
                let clump = smooth(clumps, across / CLUMP, along);
                let groove = smooth(seed, across + DRIFT * clump, along);
                let depth = groove_depth * (1.0 - UNEVENNESS * ease(clump));
                let spot = if lined < 1.0 {
                    let [x, y] = [offset.x, offset.y].map(|v| v / tool.groove_spacing / SPOT);
                    SPOT_DEPTH * groove_depth * smooth(print, x, y)
                } else {
                    0.0
                };
                let share = edge * (1.0 - (spot + (depth * groove - spot) * lined));
                let share = if pose.short <= 0.0 {
                    share
                } else {
                    // They stay in place while the tool slips.
                    let offset = offset + pose.heading * pose.traveled;
                    let [x, y] = [offset.x, offset.y].map(|v| v / PEAKS.0);
                    share * (1.0 + pose.short * PEAKS.1 * (2.0 * smooth(mix(seed, 23), x, y) - 1.0))
                };
                let stray =
                    smooth(strays, aside / spread / (STRAY_WIDTH * tool.width), along) - 0.5;
                let (bundle, next, mingled) = bundles.at((across + WANDER * (2.0 * clump - 1.0))
                    * tool.groove_spacing
                    / (0.5 * tool.width)
                    + 4.0 * STRAY * stray);
                total += share;
                let touch = if pose.drags {
                    let of = |bundle| bundles.contact(bundle, hairs.hair, pose.pressure);
                    of(bundle) * (1.0 - mingled) + of(next) * mingled
                } else {
                    1.0
                };
                // From -1 at the back to 1 at the front.
                let (middle, half) = outline.length(aside);
                let place = (ahead - middle) / half;
                let section = (0.5 * (place + 1.0) * SECTIONS as f64).max(0.0) as usize;
                let (mut furrow, mut heaped) = (0.0, kurbo::Point::ZERO);
                // The last thing they do as they pass, so more and more toward the back.
                if pose.drags && place < 0.0 {
                    furrow = (-2.0 * place).min(1.0)
                        * lined
                        * edge.min(touch)
                        * depth
                        * (1.5 * groove - 0.5).max(0.0);
                    if furrow > 0.0 {
                        let beside = |by: f64| smooth(seed, across + DRIFT * clump + by, along);
                        let side = if beside(ASIDE) < beside(-ASIDE) {
                            1.0
                        } else {
                            -1.0
                        };
                        let normal = kurbo::Vec2::new(-pose.heading.y, pose.heading.x);
                        // At least one cell away.
                        let by = (ASIDE * tool.groove_spacing * spread).max(cell);
                        heaped = pose.at + offset + normal * (side * by);
                    }
                }
                if touch > 0.0 {
                    strip.cells.push(Cell {
                        column: x,
                        row: y,
                        share,
                        bundle,
                        section: section.min(SECTIONS - 1),
                        forward: place.clamp(-1.0, 1.0),
                        beside: (next, mingled),
                        place: (pose.traveled + ahead, aside / spread),
                        touch,
                        furrow,
                        heaped,
                        sideways: {
                            // Pressure falls evenly to the rim, and paint goes down the
                            // steepest way.
                            let (out, on) = (
                                aside / (radius * radius),
                                ahead / (half_length * half_length),
                            );
                            out * out / (out * out + on * on).max(f64::MIN_POSITIVE)
                        },
                    });
                }
            }
        }
        (total, found)
    };
    footprint.total = 0.0;
    for (ring, _) in footprint.rings.iter_mut().zip(rings).filter(|r| r.1) {
        ring.clear();
    }
    for (total, found) in each(strips, fill) {
        footprint.total += total;
        for (ring, found) in footprint.rings.iter_mut().zip(found) {
            ring.extend(found);
        }
    }
    for (ring, _) in footprint.rings.iter_mut().zip(rings).filter(|r| r.1) {
        let whole: f64 = ring.iter().map(|cell| cell.2).sum();
        ring.iter_mut().for_each(|cell| cell.2 /= whole);
    }
    // The ridges rise where the tool sets off and sink to nothing where it stops.
    footprint.heaped = lined * ease((pose.remaining / half_length).min(1.0));
    for (side, rim) in footprint.rims.iter_mut().enumerate() {
        rim.clear();
        if !pose.drags {
            continue;
        }
        // Where the hairs touch half as firmly as in the middle.
        let [reached, then] = [sides, next_sides].map(|sides| {
            let wavers = 1.0 + ragged * WAVER * sides[1 - side] * lined;
            radius * wavers * (1.0 - 0.5 * tool.edge)
        });
        let uneven = smooth(mix(seed, 20 + side as i64), pose.traveled / SPILLS.0, 0.5) - 0.5;
        // They fade in and out at the ends, which have ridges of their own.
        let near = pose.traveled.min(pose.remaining) / (FADES * half_length);
        let much = ease(near.min(1.0)).max(pose.short) * (1.0 + 2.0 * SPILLS.1 * uneven);
        if much <= 0.0 {
            continue;
        }
        let sign = if side == 0 { -1.0 } else { 1.0 };
        // Points close together, each shared among the four cells around it. The ridge is
        // highest in its middle.
        let along = (3.0 * pose.step / cell).ceil().max(1.0) as usize;
        let rim_width = RIM.min(SLIMMEST * radius);
        let across = (2.0 * rim_width / cell).ceil().max(3.0) as usize;
        let place = |k: usize, count: usize| (k as f64 + 0.5) / count as f64;
        let weight = |k: usize| 1.0 - (2.0 * place(k, across) - 1.0).abs();
        let total: f64 = (0..across).map(weight).sum::<f64>() * along as f64;
        for k in 0..across {
            let share = much * weight(k) / total;
            // As the rim of a dab lies, the more of a dab it is.
            let (at, swells) = (place(k, across), SWELLS.0 + SWELLS.1);
            let (line, dab) = (rim_width * (at - 0.2), swells * at - SWELLS.1);
            let out = line + (dab - line) * pose.short;
            for step in 0..along {
                let on = place(step, along);
                let [(from, ahead), (to, next)] = pose.way;
                let ahead = ahead + (next - ahead) * on;
                let aside = kurbo::Vec2::new(-ahead.y, ahead.x) / ahead.hypot().max(1e-9) * sign;
                let point = from.lerp(to, on) + aside * (out + reached + (then - reached) * on);
                rim.extend(around(point, cell).map(|(x, y, part)| (x, y, part * share)));
            }
        }
    }
}
