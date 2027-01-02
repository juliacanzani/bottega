//! The painting file: an SVG that records how a picture was painted.
//!
//! The format is described in `docs/painting-file.md`. This crate reads and
//! checks it, and writes new marks at its end. It knows nothing about paint:
//! whether a tool or a pigment exists is the engine's business.

mod append;
mod parse;
mod write;

pub use append::check_append_only;
pub use kurbo::BezPath;
pub use parse::parse;
pub use write::{Preview, SEE_THROUGH, append, append_cleaning, micrometers, new_file};

/// Performs the files that do not name a performer: paint and other physical media.
pub const MATERIAL: &str = "material";

/// Namespace of every attribute the engine reads.
pub const NAMESPACE: &str = "urn:bottega:painting:1";

/// A painting file, read and checked.
#[derive(Debug, Clone, PartialEq)]
pub struct Painting {
    pub header: Header,
    /// In document order, which is layer order.
    pub marks: Vec<Mark>,
    /// In document order.
    pub cleanings: Vec<Cleaning>,
}

impl Painting {
    /// What to perform, in order.
    pub fn steps(&self) -> impl Iterator<Item = Step<'_>> {
        let mut cleanings = self.cleanings.iter().peekable();
        // Cleanings after the last mark come past its end.
        (0..=self.marks.len()).flat_map(move |index| {
            let before = std::iter::from_fn(|| cleanings.next_if(|c| c.after <= index));
            let mut steps: Vec<_> = before.map(Step::Clean).collect();
            steps.extend(self.marks.get(index).map(Step::Mark));
            steps
        })
    }
}

/// One thing a painting has done to it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step<'a> {
    Mark(&'a Mark),
    Clean(&'a Cleaning),
}

/// What is needed to perform the painting, apart from the marks.
#[derive(Debug, Clone, PartialEq)]
pub struct Header {
    /// Version of the engine the painting was made with.
    pub engine: String,
    /// What performs its marks. Media and surfaces are looked up among its own.
    pub performer: String,
    pub support: String,
    pub medium: String,
    pub seed: u64,
    /// Whether drying and failure apply.
    pub constraints: bool,
    /// Width of the picture, in meters.
    pub width: f64,
    /// Height of the picture, in meters.
    pub height: f64,
    /// Side of one simulation cell, in meters.
    pub cell: f64,
}

/// Brushes washed between marks, which leaves them with no paint at all.
#[derive(Debug, Clone, PartialEq)]
pub struct Cleaning {
    /// How many marks come before it.
    pub after: usize,
    /// Each by its tool and number.
    pub brushes: Vec<(String, u32)>,
    /// When it starts on the paint clock, in seconds.
    pub start: f64,
}

/// One touch of the tool, from contact to lift.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    /// Where the tool goes, in meters from the top left corner.
    pub path: BezPath,
    pub tool: String,
    /// Which of several brushes of this kind it is, from 1 up. Without a number
    /// the mark is made with a clean brush.
    pub brush: Option<u32>,
    /// Pigment names and their parts by volume, as mixed. A used brush adds what
    /// is left on it. Empty if it was not loaded, and is used as it is.
    pub pigments: Vec<(String, f64)>,
    /// Volume of paint on the tool at contact, in cubic meters, old paint
    /// included. 0 if it was not loaded.
    pub load: f64,
    pub pressure: Pressure,
    /// How the handle leans, if it does not stand upright.
    pub lean: Option<Lean>,
    /// The way the edge of a flat brush lies, if the hand holds it still. Otherwise it stays
    /// across the path.
    pub angle: Option<Angle>,
    /// Whether it lifts wet paint from beneath. With constraints on it always
    /// does, and time decides what is wet. With them off nothing dries, so each
    /// mark says.
    pub blends: bool,
    /// Whether the hand follows a ruler. Otherwise a line drawn with a pencil wanders
    /// a little.
    pub ruled: bool,
    /// When the mark starts on the paint clock, in seconds.
    pub start: f64,
}

/// Pressure along a mark, as a fraction of the tool's full working pressure.
#[derive(Debug, Clone, PartialEq)]
pub struct Pressure {
    /// Position along the path (0 to 1) and pressure (0 to 1), by position.
    stops: Vec<(f64, f64)>,
}

impl Pressure {
    /// From stops with rising positions; everything from 0 to 1.
    pub fn new(stops: Vec<(f64, f64)>) -> Option<Self> {
        let within = |v: f64| (0.0..=1.0).contains(&v);
        let valid = rising(&stops) && stops.iter().all(|&(_, v)| within(v));
        valid.then_some(Self { stops })
    }

    /// Whether the brush is lifted along the whole path.
    pub fn is_zero(&self) -> bool {
        self.stops.iter().all(|&(_, pressure)| pressure == 0.0)
    }

    /// Pressure at a position along the path, straight between stops and flat
    /// outside them.
    pub fn at(&self, position: f64) -> f64 {
        between(&self.stops, position)
    }
}

/// A direction along a mark, in degrees on the canvas: clockwise from the right, and not
/// from the path.
#[derive(Debug, Clone, PartialEq)]
pub struct Angle {
    /// Position along the path and degrees, by position.
    stops: Vec<(f64, f64)>,
}

impl Angle {
    /// From stops with rising positions from 0 to 1. Degrees may go past a full turn, so
    /// that 350 to 370 is a short one.
    pub fn new(stops: Vec<(f64, f64)>) -> Option<Self> {
        let valid = rising(&stops) && stops.iter().all(|(_, v)| v.is_finite());
        valid.then_some(Self { stops })
    }

    /// Degrees at a position along the path.
    pub fn at(&self, position: f64) -> f64 {
        between(&self.stops, position)
    }
}

/// How the handle of a tool leans along a mark.
#[derive(Debug, Clone, PartialEq)]
pub struct Lean {
    /// Position along the path and degrees from upright, by position.
    tilt: Vec<(f64, f64)>,
    /// The way the handle leans.
    toward: Angle,
}

/// Farthest a handle may lean from upright, in degrees.
pub const MOST_TILT: f64 = 80.0;

impl Lean {
    /// From stops with rising positions from 0 to 1, in degrees from upright.
    pub fn new(tilt: Vec<(f64, f64)>, toward: Angle) -> Option<Self> {
        let valid = rising(&tilt) && tilt.iter().all(|(_, v)| (0.0..=MOST_TILT).contains(v));
        valid.then_some(Self { tilt, toward })
    }

    /// Degrees from upright at a position along the path, and the way the handle leans, in
    /// degrees clockwise from the right of the canvas.
    pub fn at(&self, position: f64) -> (f64, f64) {
        (between(&self.tilt, position), self.toward.at(position))
    }
}

/// Whether there are stops, at places that rise from 0 to 1.
fn rising(stops: &[(f64, f64)]) -> bool {
    !stops.is_empty()
        && stops.iter().all(|(p, _)| (0.0..=1.0).contains(p))
        && stops.windows(2).all(|pair| pair[0].0 < pair[1].0)
}

/// The value at a place, straight between stops and flat outside them.
fn between(stops: &[(f64, f64)], position: f64) -> f64 {
    let after = stops.partition_point(|&(p, _)| p <= position);
    match (after.checked_sub(1), stops.get(after)) {
        (None, _) => stops[0].1,
        (Some(last), None) => stops[last].1,
        (Some(before), Some(&(p1, v1))) => {
            let (p0, v0) = stops[before];
            v0 + (v1 - v0) * (position - p0) / (p1 - p0)
        }
    }
}

/// Why a file was refused. Lines count from 1.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum Error {
    #[error("not well-formed: {0}")]
    Xml(String),
    #[error("line {line}: {problem}")]
    Invalid { line: u32, problem: String },
    #[error("line {line}: time runs backwards, from {before} s to {after} s")]
    TimeBackwards { line: u32, before: f64, after: f64 },
    #[error(
        "line {line}: differs from the earlier file; a Studio painting may only grow at the end"
    )]
    NotAppended { line: u32 },
}
