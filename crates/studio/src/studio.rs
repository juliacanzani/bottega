//! One painting being worked on: its file, its canvas and its clock.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use bottega_engine::{
    Library, PerformError, Performance, Picture, RenderError, Renderer, STANDARD_LIGHT, to_bytes,
};
use bottega_score::{Header, append, check_append_only, new_file, parse};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::log::{Call, Log, notes_path};
use crate::mixes::Mixes;
use crate::passage::{Passage, names};
use crate::view::{self, Region};

/// Longest side of a picture the painter is shown, in pixels.
const LONGEST: u32 = 1200;
/// Longest single wait, in minutes: a year.
const LONGEST_WAIT: f64 = 525_600.0;

#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    #[error("cannot create {path}: {error}")]
    Create { path: String, error: io::Error },
    #[error(transparent)]
    Perform(#[from] PerformError),
    #[error(transparent)]
    Render(#[from] RenderError),
    #[error("the painting cannot be stored: {0}")]
    Header(#[from] bottega_score::Error),
}

pub struct Studio {
    library: &'static Library,
    renderer: Renderer,
    header: Header,
    file: PathBuf,
    notes: PathBuf,
    log: Log,
    /// What the file holds.
    text: String,
    /// Marks in the file.
    marks: usize,
    performance: Performance<'static>,
    /// Those the painter named in passages it painted.
    mixes: Mixes,
    /// The paint clock, in seconds.
    clock: f64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Look {
    /// Name of a light. Leave out for the standard one.
    pub light: Option<String>,
    /// Part of the canvas to look at closely. Leave out for all of it.
    pub region: Option<Region>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Probe {
    /// Part of the canvas to measure. Leave out for all of it.
    pub region: Option<Region>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Wait {
    /// How long to wait, in minutes of paint time.
    pub minutes: f64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Note {
    pub text: String,
    /// True if the note is about the studio or its tools: a fault, something
    /// missing, or something they kept you from doing.
    #[serde(default)]
    pub tool_problem: bool,
}

/// A line of the notes file.
#[derive(Serialize)]
struct NoteLine<'a> {
    turn: u32,
    clock: f64,
    tool_problem: bool,
    text: &'a str,
}

impl Studio {
    /// Starts a painting in a new file, making its folder if need be. Refuses a
    /// file that exists.
    pub fn create(
        file: &Path,
        header: Header,
        library: &'static Library,
    ) -> Result<Self, OpenError> {
        let performance = Performance::new(&header, library)?;
        let renderer = pollster::block_on(Renderer::new())?;
        let text = new_file(&header, library.surfaces[&header.support].color.srgb);
        let header = parse(&text)?.header;
        let notes = notes_path(file);
        for (path, content) in [(&notes, ""), (&file.to_owned(), &text)] {
            path.parent()
                .map_or(Ok(()), std::fs::create_dir_all)
                .and_then(|()| File::create_new(path))
                .and_then(|mut f| f.write_all(content.as_bytes()))
                .map_err(|error| OpenError::Create {
                    path: path.display().to_string(),
                    error,
                })?;
        }
        let log = Log::create(file).map_err(|error| OpenError::Create {
            path: format!("the log of {}", file.display()),
            error,
        })?;
        Ok(Self {
            library,
            renderer,
            header,
            file: file.to_owned(),
            notes,
            log,
            text,
            marks: 0,
            performance,
            mixes: Mixes::default(),
            clock: 0.0,
        })
    }

    pub fn header(&self) -> &Header {
        &self.header
    }

    /// Adds a call to the log. The painting does not depend on it, so a
    /// failure is only reported.
    pub fn log(&mut self, call: &Call) {
        if let Err(error) = self.log.add(call) {
            eprintln!("the call could not be logged: {error}");
        }
    }

    pub fn library(&self) -> &'static Library {
        self.library
    }

    /// Appends a passage to the painting, all of it or none.
    pub fn paint(&mut self, passage: &Passage) -> Result<String, String> {
        let (grown, mixes) = self.with(passage)?;
        let painting = parse(&grown).map_err(|e| e.to_string())?;
        check_append_only(&self.text, &grown).map_err(|e| e.to_string())?;
        self.store(&grown)?;
        self.text = grown;
        // Performed as read back, so the canvas is the file's and no other.
        let new = &painting.marks[self.marks..];
        for mark in new {
            self.performance.add(mark).map_err(|e| e.to_string())?;
        }
        self.marks = painting.marks.len();
        self.mixes = mixes;
        let mixes = self.mixes.names();
        Ok(format!(
            "Painted {} strokes at {}. The painting now has {}.{}",
            new.len(),
            time(self.clock),
            self.marks,
            mixes.map_or(String::new(), |names| format!(" Your mixes: {names}."))
        ))
    }

    /// The flat picture with a passage added, which is not kept.
    pub fn preview(&self, passage: &Passage) -> Result<(Picture, String), String> {
        let painting = parse(&self.with(passage)?.0).map_err(|e| e.to_string())?;
        let picture = view::flat(&painting, self.library, LONGEST)?;
        let caption = format!(
            "Flat preview with the draft on top. Edges are where the paint will land; relief \
             and thinning paint are not shown. Nothing was painted. {}",
            self.scale(&picture, self.header.width * 1e3)
        );
        Ok((picture, caption))
    }

    pub fn look(&self, look: &Look) -> Result<(Picture, String), String> {
        let name = look.light.as_deref().unwrap_or(STANDARD_LIGHT);
        let lights = &self.library.lights;
        let light = lights.get(name).ok_or_else(|| {
            format!(
                "there is no light named {name}; there are {}",
                names(lights)
            )
        })?;
        let canvas = self.performance.canvas();
        let area = self.area(look.region)?;
        let medium = &self.library.media[&self.header.medium];
        let picture = view::look(
            &self.renderer,
            canvas,
            medium,
            light,
            Some(area),
            Some(LONGEST),
        )
        .map_err(|e| e.to_string())?;
        let cell = canvas.cell * 1e3;
        let caption = format!(
            "The painting under the {name} light, from [{:.1}, {:.1}] mm. {}",
            f64::from(area.left) * cell,
            f64::from(area.top) * cell,
            self.scale(&picture, f64::from(area.width) * cell)
        );
        Ok((picture, caption))
    }

    pub fn probe(&self, probe: &Probe) -> Result<String, String> {
        let area = self.area(probe.region)?;
        let canvas = self.performance.canvas();
        let (mut total, mut most, mut painted) = (0.0, 0.0_f64, 0_usize);
        let mut light = [0.0_f64; 3];
        for row in area.top..area.top + area.height {
            for column in area.left..area.left + area.width {
                let index = row as usize * canvas.columns + column as usize;
                let thickness = f64::from(canvas.thickness(index));
                total += thickness;
                most = most.max(thickness);
                painted += usize::from(thickness > 0.0);
                for (sum, band) in light.iter_mut().zip(canvas.color(index)) {
                    *sum += f64::from(band);
                }
            }
        }
        let cells = f64::from(area.width) * f64::from(area.height);
        let [r, g, b] = to_bytes(light.map(|sum| (sum / cells) as f32));
        Ok(format!(
            "Paint thickness: {:.0} micrometers on average, {:.0} at most.\n\
             Covered with paint: {:.0}%.\n\
             Average color, before lighting: #{r:02x}{g:02x}{b:02x}.\n\
             Wetness: not known. This engine does not simulate drying yet; \
             every stroke covers what is beneath it without mixing.\n\
             Paint clock: {}.",
            total / cells * 1e6,
            most * 1e6,
            painted as f64 / cells * 100.0,
            time(self.clock)
        ))
    }

    /// Moves the paint clock forward.
    pub fn wait(&mut self, wait: &Wait) -> Result<String, String> {
        if !(wait.minutes > 0.0 && wait.minutes <= LONGEST_WAIT) {
            return Err(format!(
                "minutes must be above 0 and at most {LONGEST_WAIT}, which is a year"
            ));
        }
        self.clock += wait.minutes * 60.0;
        Ok(format!("The paint clock is at {}.", time(self.clock)))
    }

    pub fn note(&self, note: &Note, turn: u32) -> Result<String, String> {
        if note.text.trim().is_empty() {
            return Err("the note is empty".to_owned());
        }
        let line = serde_json::to_string(&NoteLine {
            turn,
            clock: self.clock,
            tool_problem: note.tool_problem,
            text: &note.text,
        })
        .map_err(|e| e.to_string())?;
        fs::OpenOptions::new()
            .append(true)
            .open(&self.notes)
            .and_then(|mut file| writeln!(file, "{line}"))
            .map_err(|e| format!("the note could not be stored: {e}"))?;
        Ok("Noted.".to_owned())
    }

    /// The painting's text with a passage at its end, and the mixes there are
    /// then.
    fn with(&self, passage: &Passage) -> Result<(String, Mixes), String> {
        let mixes = self.mixes.with(&passage.mixes, self.library)?;
        let marks = passage.marks(&self.header, self.library, &mixes, self.clock)?;
        Ok((append(&self.text, &marks), mixes))
    }

    /// Replaces the file in one step, so a crash leaves the old one or the new.
    fn store(&self, text: &str) -> Result<(), String> {
        let failed = |e: io::Error| format!("the painting could not be stored: {e}");
        if fs::read_to_string(&self.file).map_err(failed)? != self.text {
            return Err(
                "the painting file was changed by something else; nothing was painted".to_owned(),
            );
        }
        let partial = self.file.with_extension("partial");
        fs::write(&partial, text).map_err(failed)?;
        fs::rename(&partial, &self.file).map_err(failed)
    }

    fn area(&self, region: Option<Region>) -> Result<bottega_engine::Area, String> {
        let [width, height] = [self.header.width, self.header.height].map(|side| side * 1e3);
        region
            .unwrap_or(Region {
                left: 0.0,
                top: 0.0,
                width,
                height,
            })
            .area(self.performance.canvas())
            .ok_or_else(|| {
                format!("the region lies off the canvas, which is {width:.0} x {height:.0} mm")
            })
    }

    /// How to turn places in a picture into places on the canvas.
    fn scale(&self, picture: &Picture, millimeters: f64) -> String {
        format!(
            "{} x {} pixels, {:.3} mm to a pixel.",
            picture.width,
            picture.height,
            millimeters / f64::from(picture.width)
        )
    }
}

/// A time on the paint clock, in the units a painter would use.
fn time(seconds: f64) -> String {
    let minutes = seconds / 60.0;
    match minutes {
        m if m < 60.0 => format!("{m:.0} min"),
        m if m < 1440.0 => format!("{:.1} h", m / 60.0),
        m => format!("{:.1} days", m / 1440.0),
    }
}
