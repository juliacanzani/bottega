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
pub const FRONT: f64 = 0.3;
/// Length of a flat tool's contact as a fraction of its width. By eye.
const FLAT_LENGTH: f64 = 0.25;

/// Size of a spot in the print of the tip, in grooves. By eye.
const SPOT: f64 = 1.5;
/// Depth of those spots against that of the grooves. By eye.
const SPOT_DEPTH: f64 = 0.5;
/// How much sooner bundles part than the grooves appear. By eye.
const PARTING: f64 = 4.0;
/// Farthest a bundle strays sideways along a stroke, in grooves. By eye.
const WANDER: f64 = 0.8;

/// Most bundles of hairs that a tool can have.
pub const LANES: usize = 32;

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
}

/// Share of the paint each cell under the tool receives.
#[derive(Default)]
pub struct Footprint {
    /// Column, row, share and bundle. Cells may lie outside the canvas.
    pub cells: Vec<(i64, i64, f64, usize)>,
    /// Sum of the shares if every bundle touched.
    pub total: f64,
    /// From 0 where the tool is only set down to 1 once its hairs draw lines.
    pub lined: f64,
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
    match tool.shape {
        Shape::Round => 0.5 * tool.width,
        Shape::Flat => 0.5 * tool.width * FLAT_LENGTH.hypot(1.0),
    }
}

/// Half the width of the contact at a given pressure, in meters.
pub fn radius(tool: &Tool, pressure: f64) -> f64 {
    0.5 * tool.width * spread(tool, pressure)
}

/// Width of the contact as a fraction of its full width.
pub fn spread(tool: &Tool, pressure: f64) -> f64 {
    tool.light_touch + (1.0 - tool.light_touch) * pressure
}

/// How fully the tool touches at a distance from its middle, where 1 is its edge.
pub fn fade(distance: f64, edge: f64) -> f64 {
    ease(((1.0 - distance) / edge).clamp(0.0, 1.0))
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
    let radius = radius(tool, pose.pressure);
    let spread = spread(tool, pose.pressure);
    let clumps = mix(seed, 1);
    let center = |v: f64| (v / cell).floor() as i64;
    let half_length = half_length(tool, pose.pressure);
    let lined = ease((0.5 * pose.traveled / half_length).min(1.0));
    footprint.lined = lined;
    let print = mix(seed, 2);
    let parted = (PARTING * lined).min(1.0);
    let reach = match tool.shape {
        Shape::Round => radius,
        Shape::Flat => radius.hypot(half_length),
    };
    let reach = (reach / cell).ceil() as i64;
    let (column, row) = (center(pose.at.x), center(pose.at.y));
    for y in row - reach..=row + reach {
        for x in column - reach..=column + reach {
            let offset =
                kurbo::Point::new((x as f64 + 0.5) * cell, (y as f64 + 0.5) * cell) - pose.at;
            let edge = match tool.shape {
                Shape::Round => fade(offset.hypot() / radius, tool.edge),
                Shape::Flat => {
                    let across = pose.heading.cross(offset).abs() / radius;
                    let along = pose.heading.dot(offset).abs() / half_length;
                    fade(across, tool.edge) * fade(along, FRONT)
                }
            };
            if edge <= 0.0 {
                continue;
            }
            // Hairs spread with the tool, so a groove belongs to a place on the
            // tool and not to a distance from its middle.
            let across = pose.heading.cross(offset) / spread / tool.groove_spacing;
            let along = (pose.traveled + pose.heading.dot(offset)) / GROOVE_LENGTH;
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
            let bundle = bundles.at(
                (across + WANDER * (2.0 * clump - 1.0)) * tool.groove_spacing / (0.5 * tool.width),
            );
            footprint.total += share;
            let share = share * (1.0 - parted * (1.0 - bundles.contact(bundle, pose.pressure)));
            if share > 0.0 {
                footprint.cells.push((x, y, share, bundle));
            }
        }
    }
}
