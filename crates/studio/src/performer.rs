//! What performs a score. The studio and the command line know performers only through
//! [`Performer`], so a new one is one more implementation and a line in [`performer`].

use bottega_engine::{
    Area, Brushes, Library, Model, PerformError, Picture, RenderError, STANDARD_LIGHT, Shares,
};
use bottega_score::{Cleaning, Header, MATERIAL, Mark, Painting, Step};

use crate::kit::Kit;
use crate::marbling::Marbled;
use crate::material::Material;
use crate::view::Swatch;

#[derive(Debug, thiserror::Error)]
pub enum PerformerError {
    #[error("there is no performer named {0}")]
    Unknown(String),
    #[error(transparent)]
    Perform(#[from] PerformError),
    #[error(transparent)]
    Render(#[from] RenderError),
}

/// The performer a file names, before its first mark.
pub fn performer<'a>(
    header: &Header,
    library: &'a Library,
) -> Result<Box<dyn Performer + 'a>, PerformerError> {
    match &*header.performer {
        MATERIAL => match library.media.get(&header.medium).map(|m| &m.model) {
            Some(Model::Marbling(_)) => Ok(Box::new(Marbled::new(header, library)?)),
            _ => Ok(Box::new(Material::new(header, library)?)),
        },
        name => Err(PerformerError::Unknown(name.to_owned())),
    }
}

/// Performs the marks of one score, shows how things stand, and tells a painter how to
/// work with it.
pub trait Performer: Send {
    /// Performs the next mark. Changes nothing if it cannot.
    fn add(&mut self, mark: &Mark) -> Result<(), PerformError>;

    /// Cleans brushes. Changes nothing if it cannot.
    fn clean(&mut self, cleaning: &Cleaning) -> Result<(), PerformError>;

    fn brushes(&self) -> &Brushes;

    /// Names of the lights it can be seen under.
    fn lights(&self) -> Vec<&str>;

    /// The finished look of things as they stand. Call [`light`] first.
    fn look(&self, view: &View) -> Result<Picture, String>;

    /// What draws its pictures.
    fn device(&self) -> &str;

    /// Marks drawn quickly over things as they stand at a time on the paint clock,
    /// without performing them. Each comes with what it is really made with.
    fn draft(&self, marks: &[(Mark, Shares)], now: f64, longest: u32) -> Result<Picture, String>;

    /// How a preview differs from committing the passage.
    fn draft_description(&self) -> &'static str;

    /// What a part of the picture measures, at a time on the paint clock.
    fn probe(&self, area: Area, now: f64) -> String;

    /// The bare support in sRGB, for the flat preview that the file holds.
    fn ground(&self) -> [u8; 3];

    /// How a mix looks.
    fn swatch(&self, pigments: &[(String, f64)]) -> Swatch;

    /// What the painter is told of the studio, given its turns.
    fn instructions(&self, turns: u32, kit: Option<&Kit>) -> String;

    /// What the painter is told of a tool, or None if this performer has no use for it.
    fn describe(&self, tool: &str, kit: Option<&Kit>) -> Option<Described>;
}

/// How to look at a picture.
#[derive(Debug, Clone, Copy)]
pub struct View<'a> {
    pub light: &'a str,
    /// The part to show. None shows all of it.
    pub area: Option<Area>,
    /// Most pixels to a side.
    pub longest: Option<u32>,
}

impl Default for View<'_> {
    fn default() -> Self {
        Self {
            light: STANDARD_LIGHT,
            area: None,
            longest: None,
        }
    }
}

/// A studio tool as one performer offers it.
pub struct Described {
    pub text: String,
    /// Arguments that mean nothing to this performer, at any depth.
    pub without: &'static [&'static str],
}

impl From<String> for Described {
    fn from(text: String) -> Self {
        Self { text, without: &[] }
    }
}

/// Refuses a light that the performer does not have.
pub fn light(performer: &dyn Performer, name: &str) -> Result<(), String> {
    let lights = performer.lights();
    if lights.contains(&name) {
        return Ok(());
    }
    Err(format!(
        "there is no light named {name}; there are {}",
        lights.join(", ")
    ))
}

/// Performs a whole painting from the bare support.
pub fn play(performer: &mut dyn Performer, painting: &Painting) -> Result<(), PerformError> {
    for step in painting.steps() {
        match step {
            Step::Mark(mark) => performer.add(mark)?,
            Step::Clean(cleaning) => performer.clean(cleaning)?,
        }
    }
    Ok(())
}
