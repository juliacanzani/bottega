//! Contact: where the tool touches, and how hard.
//!
//! Crude on purpose. The footprint is a disc that widens with pressure, with
//! grooves that stay put across the tool. The deformation table replaces it.

use crate::config::Tool;
use crate::noise::{ease, smooth};

/// Distance along the stroke over which a groove changes, in meters. By eye.
const GROOVE_LENGTH: f64 = 0.03;
/// Part of the radius over which the edge fades out. By eye.
const EDGE: f64 = 0.3;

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
    /// Column, row and share. Cells may lie outside the canvas.
    pub cells: Vec<(i64, i64, f64)>,
    /// Sum of the shares.
    pub total: f64,
}

/// Width of the track a tool leaves at a given pressure, in meters.
pub fn track_width(tool: &Tool, pressure: f64) -> f64 {
    2.0 * radius(tool, pressure)
}

/// Radius of the contact at a given pressure, in meters.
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
    let center = |v: f64| (v / cell).floor() as i64;
    let reach = (radius / cell).ceil() as i64;
    let (column, row) = (center(pose.at.x), center(pose.at.y));
    for y in row - reach..=row + reach {
        for x in column - reach..=column + reach {
            let offset =
                kurbo::Point::new((x as f64 + 0.5) * cell, (y as f64 + 0.5) * cell) - pose.at;
            let distance = offset.hypot() / radius;
            if distance >= 1.0 {
                continue;
            }
            let edge = ease(((1.0 - distance) / EDGE).min(1.0));
            // Hairs spread with the tool, so a groove belongs to a place on the
            // tool and not to a distance from its middle.
            let across = pose.heading.cross(offset) / spread;
            let along = pose.traveled + pose.heading.dot(offset);
            let groove = smooth(seed, across / tool.groove_spacing, along / GROOVE_LENGTH);
            let share = edge * (1.0 - tool.groove_depth * groove);
            footprint.cells.push((x, y, share));
            footprint.total += share;
        }
    }
}
