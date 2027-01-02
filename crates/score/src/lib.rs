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
pub use write::{Preview, SEE_THROUGH, append, append_cleaning, new_file};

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
        let valid = !stops.is_empty()
            && stops.iter().all(|&(p, v)| within(p) && within(v))
            && stops.windows(2).all(|pair| pair[0].0 < pair[1].0);
        valid.then_some(Self { stops })
    }

    /// Pressure at a position along the path, straight between stops and flat
    /// outside them.
    pub fn at(&self, position: f64) -> f64 {
        let after = self.stops.partition_point(|&(p, _)| p <= position);
        match (after.checked_sub(1), self.stops.get(after)) {
            (None, _) => self.stops[0].1,
            (Some(last), None) => self.stops[last].1,
            (Some(before), Some(&(p1, v1))) => {
                let (p0, v0) = self.stops[before];
                v0 + (v1 - v0) * (position - p0) / (p1 - p0)
            }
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
