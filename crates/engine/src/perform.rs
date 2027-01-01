//! Runs a painting's marks over a fresh canvas.

use bottega_score::{Mark, Painting};
use kurbo::{PathEl, Point, Vec2};

use crate::canvas::Canvas;
use crate::config::{Library, Tool};
use crate::contact::{Footprint, Pose, press, radius, spread};
use crate::force::{Load, deposit};
use crate::noise::mix;
use crate::optics::Optics;

/// Distance between presses, as a fraction of the contact's radius. Close
/// enough that the presses do not show.
const PRESS_SPACING: f64 = 0.1;
/// Most cells a canvas may have, which keeps a mistyped cell size from taking
/// all memory. About 6 GB of state.
const MOST_CELLS: f64 = 1.0e8;

#[derive(Debug, thiserror::Error)]
pub enum PerformError {
    #[error("there is no {kind} named {name}")]
    Unknown { kind: &'static str, name: String },
    #[error("the canvas would need {0:.0} million cells; use a larger cell")]
    TooLarge(f64),
}

/// Performs a painting from bare support to its last mark.
pub fn perform(painting: &Painting, library: &Library) -> Result<Canvas, PerformError> {
    let header = &painting.header;
    let surface = find(&library.surfaces, "surface", &header.support)?;
    find(&library.media, "medium", &header.medium)?;

    // Only the pigments the painting uses get a plane of their own.
    let mut names: Vec<&str> = Vec::new();
    for mark in &painting.marks {
        for (name, _) in &mark.pigments {
            if !names.contains(&name.as_str()) {
                names.push(name);
            }
        }
    }
    let optics = names
        .iter()
        .map(|name| {
            let pigment = find(&library.pigments, "pigment", name)?;
            Ok(Optics::from_masstone(
                pigment.masstone.linear,
                pigment.scattering,
            ))
        })
        .collect::<Result<_, PerformError>>()?;

    let size = (header.width / header.cell).round() * (header.height / header.cell).round();
    if size > MOST_CELLS {
        return Err(PerformError::TooLarge(size / 1.0e6));
    }
    let grid = [header.width, header.height].map(|side| (side / header.cell).round() as usize);
    let mut canvas = Canvas::new(
        (grid[0], grid[1]),
        header.cell,
        surface,
        header.seed,
        optics,
    );

    let tools = painting
        .marks
        .iter()
        .map(|mark| find(&library.tools, "tool", &mark.tool))
        .collect::<Result<Vec<_>, _>>()?;
    for (index, (mark, tool)) in painting.marks.iter().zip(tools).enumerate() {
        let number = index as u32 + 1;
        let seed = mix(header.seed, i64::from(number));
        perform_mark(&mut canvas, mark, tool, number, seed, &names);
    }
    Ok(canvas)
}

fn find<'a, T>(
    from: &'a std::collections::BTreeMap<String, T>,
    kind: &'static str,
    name: &str,
) -> Result<&'a T, PerformError> {
    from.get(name).ok_or_else(|| PerformError::Unknown {
        kind,
        name: name.to_owned(),
    })
}

fn perform_mark(
    canvas: &mut Canvas,
    mark: &Mark,
    tool: &Tool,
    number: u32,
    seed: u64,
    names: &[&str],
) {
    let parts: f64 = mark.pigments.iter().map(|(_, parts)| parts).sum();
    let mut load = Load {
        volume: mark.load,
        pigments: mark
            .pigments
            .iter()
            .map(|(name, part)| {
                let index = names
                    .iter()
                    .position(|n| n == name)
                    .expect("collected above");
                (index, part / parts)
            })
            .collect(),
    };
    let route = Route::new(mark, canvas.cell);
    let mut footprint = Footprint::default();
    let mut paint = Vec::new();
    let mut traveled = 0.0;
    loop {
        let position = if route.length > 0.0 {
            traveled / route.length
        } else {
            0.0
        };
        let pressure = mark.pressure.at(position);
        let radius = radius(tool, pressure);
        let step = (PRESS_SPACING * radius).max(canvas.cell);
        if pressure > 0.0 {
            let (at, heading) = route.at(traveled);
            let pose = Pose {
                at,
                heading,
                pressure,
                traveled,
            };
            press(tool, &pose, canvas.cell, seed, &mut footprint);
            // A dab gives up what a stroke as long as its contact would.
            let distance = if route.length > 0.0 {
                step.min(route.length - traveled)
            } else {
                2.0 * radius
            };
            let released = 1.0 - (-distance * spread(tool, pressure) / tool.release_length).exp();
            deposit(canvas, number, &mut load, released, &footprint, &mut paint);
        }
        traveled += step;
        if traveled >= route.length {
            break;
        }
    }
}

/// A path as straight pieces, measured by distance along it.
struct Route {
    /// Each point, with its distance from the start.
    points: Vec<(f64, Point)>,
    length: f64,
}

impl Route {
    fn new(mark: &Mark, cell: f64) -> Self {
        let mut points: Vec<(f64, Point)> = Vec::new();
        let mut add = |point: Point| match points.last() {
            None => points.push((0.0, point)),
            Some(&(so_far, last)) if last != point => {
                points.push((so_far + last.distance(point), point));
            }
            Some(_) => {}
        };
        let mut first = Point::ZERO;
        kurbo::flatten(&mark.path, 0.1 * cell, |element| match element {
            PathEl::MoveTo(p) => {
                first = p;
                add(p);
            }
            PathEl::LineTo(p) => add(p),
            PathEl::ClosePath => add(first),
            PathEl::QuadTo(..) | PathEl::CurveTo(..) => unreachable!("flattened"),
        });
        let length = points.last().map_or(0.0, |p| p.0);
        Self { points, length }
    }

    /// Position and direction at a distance along the path.
    fn at(&self, distance: f64) -> (Point, Vec2) {
        let after = self.points.partition_point(|p| p.0 <= distance);
        let after = after.clamp(1, self.points.len().max(2) - 1);
        let Some(&(d1, p1)) = self.points.get(after) else {
            return (self.points[0].1, Vec2::new(1.0, 0.0));
        };
        let (d0, p0) = self.points[after - 1];
        let heading = (p1 - p0) / (d1 - d0);
        (p0 + heading * (distance - d0), heading)
    }
}
