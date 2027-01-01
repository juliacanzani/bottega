//! Contact: where the tool touches, and how hard.
//!
//! Crude on purpose. The footprint is a disc, or a rectangle for a flat tool,
//! that widens with pressure, with grooves in uneven clumps that stay near one
//! place across the tool. The deformation table replaces it.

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
/// Part of the radius over which the edge fades out. By eye.
const EDGE: f64 = 0.3;
/// The same for the sides of a flat tool, which are crisper. By eye.
const FLAT_EDGE: f64 = 0.08;
/// Length of a flat tool's contact as a fraction of its width. By eye.
const FLAT_LENGTH: f64 = 0.25;

/// Strips across the tool that carry lifted paint apart from one another. By
/// eye.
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
    /// Column, row, share and lane. Cells may lie outside the canvas.
    pub cells: Vec<(i64, i64, f64, usize)>,
    /// Sum of the shares.
    pub total: f64,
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

/// Presses the tool down and fills `footprint` with what it touches.
pub fn press(tool: &Tool, pose: &Pose, cell: f64, seed: u64, footprint: &mut Footprint) {
    footprint.cells.clear();
    footprint.total = 0.0;
    let radius = radius(tool, pose.pressure);
    let spread = spread(tool, pose.pressure);
    let clumps = mix(seed, 1);
    let center = |v: f64| (v / cell).floor() as i64;
    let half_length = half_length(tool, pose.pressure);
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
            let fade = |distance: f64, edge: f64| ease(((1.0 - distance) / edge).clamp(0.0, 1.0));
            let edge = match tool.shape {
                Shape::Round => fade(offset.hypot() / radius, EDGE),
                Shape::Flat => {
                    let across = pose.heading.cross(offset).abs() / radius;
                    let along = pose.heading.dot(offset).abs() / half_length;
                    fade(across, FLAT_EDGE) * fade(along, EDGE)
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
            let share = edge * (1.0 - depth * groove);
            let side = 0.5 + 0.5 * pose.heading.cross(offset) / radius;
            let lane = ((side * LANES as f64) as usize).min(LANES - 1);
            footprint.cells.push((x, y, share, lane));
            footprint.total += share;
        }
    }
}
