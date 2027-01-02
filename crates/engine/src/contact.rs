//! Contact: where the tool touches, and how hard.
//!
//! Crude on purpose. The footprint is a disc, or a rectangle for a flat tool,
//! that widens with pressure, with the hairs in bundles and grooves between them in
//! uneven clumps. A tool that is only set down leaves the print of its
//! tip, and the hairs draw lines as it travels. The deformation table replaces it.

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
/// Width of the ridges beside the contact, in meters. By eye.
const RIM: f64 = 0.0007;
/// Distance along the stroke over which more or less spills, in meters, and how much that
/// varies. By eye.
const SPILLS: (f64, f64) = (0.005, 0.8);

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
    /// Distance traveled since the mark began, in meters.
    pub traveled: f64,
    /// Distance to the end of the mark, in meters.
    pub remaining: f64,
    /// Distance to the next press, in meters.
    pub step: f64,
    /// Whether the mark goes anywhere or is a dab.
    pub drags: bool,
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
}

/// Share of the paint each cell under the tool receives.
#[derive(Default)]
pub struct Footprint {
    /// They may lie outside the canvas.
    pub cells: Vec<Cell>,
    /// Sum of the shares if every bundle touched.
    pub total: f64,
    /// From 0 where the tool is only set down to 1 once its hairs draw lines.
    pub lined: f64,
    /// Cells just outside the contact, by the first and the last of its bundles, and the
    /// part of what spills there that each receives. Those come to more or less than 1, as
    /// more or less spills.
    pub rims: [Vec<(i64, i64, f64)>; 2],
    /// Cells around a tool that is only set down, and the part of what it squeezes out
    /// that each receives.
    pub ring: Vec<(i64, i64, f64)>,
}

/// Width of the track a tool leaves at a given pressure, in meters.
pub fn track_width(tool: &Tool, pressure: f64) -> f64 {
    2.0 * radius(tool, pressure)
}

/// How far the contact reaches along the direction of travel, in meters.
pub fn contact_length(tool: &Tool, pressure: f64) -> f64 {
    2.0 * half_length(tool, pressure)
}

pub fn half_length(tool: &Tool, pressure: f64) -> f64 {
    match tool.shape {
        Shape::Round => radius(tool, pressure),
        Shape::Flat => FLAT_LENGTH * radius(tool, pressure),
    }
}

/// Farthest the contact ever reaches from its middle, in meters.
pub fn farthest(tool: &Tool) -> f64 {
    let longest = 1.0 + tool.ragged;
    match tool.shape {
        Shape::Round => 0.5 * tool.width * longest,
        Shape::Flat => 0.5 * tool.width * longest * FLAT_LENGTH.hypot(1.0),
    }
}

/// Half the width of the contact at a given pressure, in meters.
pub fn radius(tool: &Tool, pressure: f64) -> f64 {
    0.5 * tool.width * spread(tool, pressure)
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
struct Strip {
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
    footprint.cells.clear();
    footprint.total = 0.0;
    footprint.ring.clear();
    let radius = radius(tool, pose.pressure);
    let spread = spread(tool, pose.pressure);
    let clumps = mix(seed, 1);
    let strays = mix(seed, 8);
    let center = |v: f64| (v / cell).floor() as i64;
    let half_length = half_length(tool, pose.pressure);
    let lined = ease((0.5 * pose.traveled / half_length).min(1.0));
    footprint.lined = lined;
    let print = mix(seed, 2);
    let reach = match tool.shape {
        Shape::Round => radius,
        Shape::Flat => radius.hypot(half_length),
    };
    let outside = if pose.drags { 0.0 } else { SWELLS.0 };
    let reach = ((reach * (1.0 + tool.ragged) + outside) / cell).ceil() as i64;
    let sides = [3, 4].map(|k| {
        let wave = |k: i64, length: f64| smooth(mix(seed, k), pose.traveled / length, 0.5) - 0.5;
        1.3 * wave(k, WAVER_LENGTH) + 0.7 * wave(k + 10, WAVER_LENGTH / 5.0)
    });
    // What depends only on the place across the tool, worked out once a press.
    let finest = 0.5 * cell;
    let fringe = FRINGE[usize::from(tool.shape == Shape::Flat)];
    // To the corners of the square that is looked at below.
    let most = 3 * reach + 4;
    let strips: Vec<Strip> = (-most..=most)
        .map(|k| {
            let hair = k as f64 * finest / spread / tool.groove_spacing;
            let drift = pose.traveled / GAP_LENGTH;
            let tip = |end: u64| {
                let tuft = smooth(end, hair / CLUMP, drift);
                0.9 * tuft + 1.1 * smooth(mix(end, 1), 1.6 * hair, drift) - 1.0
            };
            Strip {
                tips: [tip(mix(seed, 5)), tip(mix(seed, 6))],
                hair: smooth(print, hair, drift),
            }
        })
        .collect();
    let (column, row) = (center(pose.at.x), center(pose.at.y));
    for y in row - reach..=row + reach {
        for x in column - reach..=column + reach {
            let offset =
                kurbo::Point::new((x as f64 + 0.5) * cell, (y as f64 + 0.5) * cell) - pose.at;
            let (ahead, aside) = (pose.heading.dot(offset), pose.heading.cross(offset));
            let strip = &strips[((aside / finest).round() as i64 + most) as usize];
            // Tips differ in length, in tufts and hair by hair, so neither end of
            // the contact is a clean curve, nor are its sides quite straight. A
            // tool only set down leaves an uneven blot.
            let (ahead_of, aside_of) = if tool.ragged > 0.0 {
                let blot = if lined < 1.0 {
                    let out = BLOT_LOBES * offset / offset.hypot().max(cell);
                    BLOT * (2.0 * smooth(mix(seed, 7), out.x, out.y) - 1.0)
                } else {
                    0.0
                };
                let of = |dab: f64, line: f64| 1.0 + tool.ragged * (dab + (line - dab) * lined);
                let tip = strip.tips[usize::from(ahead < 0.0)];
                (
                    of(blot + fringe * tip, tip),
                    of(blot, WAVER * sides[usize::from(aside < 0.0)]),
                )
            } else {
                (1.0, 1.0)
            };
            let edge = match tool.shape {
                Shape::Round => fade(
                    (ahead / ahead_of).hypot(aside / aside_of) / radius,
                    tool.edge,
                ),
                Shape::Flat => {
                    let across = aside.abs() / aside_of / radius;
                    let along = ahead.abs() / ahead_of / half_length;
                    fade(across, tool.edge) * fade(along, FRONT)
                }
            };
            if !pose.drags {
                // How far outside the hairs it lies, where they touch half as firmly as in
                // the middle.
                let out = match tool.shape {
                    Shape::Round => {
                        (ahead / ahead_of).hypot(aside / aside_of)
                            - radius * (1.0 - 0.5 * tool.edge)
                    }
                    Shape::Flat => (aside.abs() / aside_of - radius * (1.0 - 0.5 * tool.edge))
                        .max(ahead.abs() / ahead_of - half_length * (1.0 - 0.5 * FRONT)),
                };
                let high = if out > 0.0 {
                    1.0 - out / SWELLS.0
                } else {
                    (1.0 + out / SWELLS.1.min(0.25 * half_length))
                        .max(0.0)
                        .powi(2)
                };
                if high > 0.0 {
                    let way = BLOT_LOBES * offset / offset.hypot().max(cell);
                    let uneven = 0.7 * smooth(mix(seed, 22), way.x, way.y)
                        + 0.3 * smooth(mix(seed, 24), 3.0 * way.x, 3.0 * way.y);
                    let uneven = (3.0 * uneven - 1.5).clamp(-1.0, 1.0);
                    let part = high * (1.0 + LOPSIDED * uneven);
                    footprint.ring.push((x, y, part));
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
            let depth = tool.groove_depth * (1.0 - UNEVENNESS * ease(clump));
            let spot = if lined < 1.0 {
                let [x, y] = [offset.x, offset.y].map(|v| v / tool.groove_spacing / SPOT);
                SPOT_DEPTH * tool.groove_depth * smooth(print, x, y)
            } else {
                0.0
            };
            let share = edge * (1.0 - (spot + (depth * groove - spot) * lined));
            let share = if pose.drags {
                share
            } else {
                let [x, y] = [offset.x, offset.y].map(|v| v / PEAKS.0);
                share * (1.0 + PEAKS.1 * (2.0 * smooth(mix(seed, 23), x, y) - 1.0))
            };
            let stray = smooth(strays, aside / spread / (STRAY_WIDTH * tool.width), along) - 0.5;
            let (bundle, next, mingled) = bundles.at((across + WANDER * (2.0 * clump - 1.0))
                * tool.groove_spacing
                / (0.5 * tool.width)
                + 4.0 * STRAY * stray);
            footprint.total += share;
            let touch = if pose.drags {
                let of = |bundle| bundles.contact(bundle, strip.hair, pose.pressure);
                of(bundle) * (1.0 - mingled) + of(next) * mingled
            } else {
                1.0
            };
            // From -1 at the back to 1 at the front. Near the sides of a round tool
            // the parts would be shorter than the way between presses, and the
            // paint laid in beads.
            let place = match tool.shape {
                Shape::Round => {
                    let half = (radius * radius - aside * aside).max(0.0).sqrt();
                    ahead / half.max(0.5 * radius)
                }
                Shape::Flat => ahead / half_length,
            };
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
                footprint.cells.push(Cell {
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
                });
            }
        }
    }
    let whole: f64 = footprint.ring.iter().map(|cell| cell.2).sum();
    footprint.ring.iter_mut().for_each(|cell| cell.2 /= whole);
    for (side, rim) in footprint.rims.iter_mut().enumerate() {
        rim.clear();
        if !pose.drags {
            continue;
        }
        // Where the hairs touch half as firmly as in the middle.
        let wavers = 1.0 + tool.ragged * WAVER * sides[1 - side] * lined;
        let reached = radius * wavers * (1.0 - 0.5 * tool.edge);
        let uneven = smooth(mix(seed, 20 + side as i64), pose.traveled / SPILLS.0, 0.5) - 0.5;
        // The ridges rise where the tool sets off and sink to nothing where it stops.
        let ends = lined * ease((pose.remaining / half_length).min(1.0));
        let much = ends * (1.0 + 2.0 * SPILLS.1 * uneven);
        if much <= 0.0 {
            continue;
        }
        let sign = if side == 0 { -1.0 } else { 1.0 };
        let normal = kurbo::Vec2::new(-pose.heading.y, pose.heading.x) * sign;
        // Points close together, each shared among the four cells around it. The ridge is
        // highest in its middle.
        let along = (2.0 * pose.step / cell).ceil().max(1.0) as usize;
        let across = (2.0 * RIM / cell).ceil().max(3.0) as usize;
        let place = |k: usize, count: usize| (k as f64 + 0.5) / count as f64;
        let weight = |k: usize| 1.0 - (2.0 * place(k, across) - 1.0).abs();
        let total: f64 = (0..across).map(weight).sum::<f64>() * along as f64;
        for k in 0..across {
            let share = much * weight(k) / total;
            let out = reached + RIM * (place(k, across) - 0.2);
            for step in 0..along {
                let point =
                    pose.at + normal * out + pose.heading * (place(step, along) * pose.step);
                rim.extend(around(point, cell).map(|(x, y, part)| (x, y, part * share)));
            }
        }
    }
}
