//! Runs a painting's marks over a fresh canvas.

use bottega_score::{Cleaning, Header, Mark, Painting};
use kurbo::{PathEl, Point, Vec2};

use crate::brush::Brushes;
use crate::canvas::Canvas;
use crate::config::{Library, Tool};
use crate::contact::{Footprint, Pose, contact_length, farthest, half_length, press, spread};
use crate::force::{Load, Scratch, deposit};
use crate::noise::mix;

/// Distance between presses, as a fraction of half the contact's length. Close
/// enough that the presses do not show.
const PRESS_SPACING: f64 = 0.1;
/// Relief is measured against the mean height this far around, in meters. The
/// hairs give way to anything broader. By eye, and wider than a groove.
const RELIEF_REACH: f64 = 0.001;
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

/// A painting being performed, one mark at a time.
pub struct Performance<'a> {
    library: &'a Library,
    seed: u64,
    marks: u32,
    /// Pigments met so far, in the order of the canvas's planes.
    pigments: Vec<String>,
    canvas: Canvas,
    /// Brushes with numbers, which keep their paint from mark to mark.
    brushes: Brushes,
}

impl<'a> Performance<'a> {
    /// Sets up the bare support.
    pub fn new(header: &Header, library: &'a Library) -> Result<Self, PerformError> {
        let surface = find(&library.surfaces, "surface", &header.support)?;
        find(&library.media, "medium", &header.medium)?;
        let [columns, rows] =
            [header.width, header.height].map(|side| (side / header.cell).round());
        if columns * rows > MOST_CELLS {
            return Err(PerformError::TooLarge(columns * rows / 1.0e6));
        }
        let grid = (columns as usize, rows as usize);
        Ok(Self {
            library,
            seed: header.seed,
            marks: 0,
            pigments: Vec::new(),
            canvas: Canvas::new(grid, header.cell, surface, header.seed),
            brushes: Brushes::default(),
        })
    }

    /// Performs the next mark. Changes nothing if the mark names a tool or
    /// pigment that does not exist.
    pub fn add(&mut self, mark: &Mark) -> Result<(), PerformError> {
        let tool = find(&self.library.tools, "tool", &mark.tool)?;
        for (name, _) in &mark.pigments {
            find(&self.library.pigments, "pigment", name)?;
        }
        let parts: f64 = mark.pigments.iter().map(|(_, parts)| parts).sum();
        let recipe: Vec<(usize, f64)> = mark
            .pigments
            .iter()
            .map(|(name, part)| (self.plane(name), part / parts))
            .collect();
        self.marks += 1;
        let brush = mark.brush.map(|number| (mark.tool.clone(), number));
        let mut load = match &brush {
            Some(brush) => self.brushes.load(brush, tool, &recipe, mark.load),
            None => Load {
                volume: mark.load,
                pigments: recipe.clone(),
            },
        };
        let seed = mix(self.seed, i64::from(self.marks));
        perform_mark(&mut self.canvas, mark, tool, self.marks, seed, &mut load);
        if let Some(brush) = brush {
            self.brushes.put_down(brush, recipe, load);
        }
        Ok(())
    }

    /// Cleans brushes. Changes nothing if one is of a kind that does not exist.
    pub fn clean(&mut self, cleaning: &Cleaning) -> Result<(), PerformError> {
        for (tool, _) in &cleaning.brushes {
            find(&self.library.tools, "tool", tool)?;
        }
        for brush in &cleaning.brushes {
            self.brushes.clean(brush);
        }
        Ok(())
    }

    pub fn canvas(&self) -> &Canvas {
        &self.canvas
    }

    /// The canvas plane holding a pigment, added when the pigment is new.
    fn plane(&mut self, name: &str) -> usize {
        if let Some(index) = self.pigments.iter().position(|n| n == name) {
            return index;
        }
        self.pigments.push(name.to_owned());
        self.canvas
            .add_pigment(self.library.pigments[name].optics());
        self.pigments.len() - 1
    }
}

/// Performs a painting from bare support to its last mark.
pub fn perform(painting: &Painting, library: &Library) -> Result<Canvas, PerformError> {
    let mut performance = Performance::new(&painting.header, library)?;
    let mut cleanings = painting.cleanings.iter().peekable();
    for (index, mark) in painting.marks.iter().enumerate() {
        while let Some(cleaning) = cleanings.next_if(|c| c.after <= index) {
            performance.clean(cleaning)?;
        }
        performance.add(mark)?;
    }
    for cleaning in cleanings {
        performance.clean(cleaning)?;
    }
    Ok(performance.canvas)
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
    load: &mut Load,
) {
    let route = Route::new(mark, canvas.cell);
    let mut footprint = Footprint::default();
    let mut scratch = Scratch::default();
    let bounds = mark
        .path
        .control_box()
        .inflate(farthest(tool), farthest(tool));
    canvas.measure_relief(bounds, RELIEF_REACH);
    let mut traveled = 0.0;
    loop {
        let position = if route.length > 0.0 {
            traveled / route.length
        } else {
            0.0
        };
        let pressure = mark.pressure.at(position);
        let step = (PRESS_SPACING * half_length(tool, pressure)).max(canvas.cell);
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
                contact_length(tool, pressure)
            };
            let released = 1.0 - (-distance * spread(tool, pressure) / tool.release_length).exp();
            deposit(
                canvas,
                number,
                load,
                released,
                &footprint,
                tool.hiding_thickness,
                &mut scratch,
            );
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
