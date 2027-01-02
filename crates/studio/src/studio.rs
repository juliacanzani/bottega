//! One painting being worked on: its file, its canvas and its clock.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use bottega_engine::{Brushes, Library, Picture, STANDARD_LIGHT, Shares, grid};
use bottega_score::{
    Cleaning, Header, Mark, append, append_cleaning, check_append_only, new_file, parse,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::kit::{self, Kit};
use crate::log::{Call, Log, notes_path};
use crate::mixes::{Mixes, Recipe};
use crate::passage::{LEFT_OUT, Passage, Sent, without_empty};
use crate::performer::{Performer, PerformerError, View, light, performer};
use crate::view::{self, Region};

/// Longest side of a picture the painter is shown, in pixels.
const LONGEST: u32 = 1200;
/// Time it takes to clean one brush, in seconds of paint time. By eye.
const CLEANING: f64 = 60.0;
/// The share of a picture's longer side that squinting blurs each way. By eye.
const SQUINT: u32 = 60;
/// Mixes shown in one picture.
const MOST_SWATCHES: usize = 12;
/// Longest single wait, in minutes: a year.
const LONGEST_WAIT: f64 = 525_600.0;

#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    #[error("cannot create {path}: {error}")]
    Create { path: String, error: io::Error },
    #[error(transparent)]
    Performer(#[from] PerformerError),
    #[error("the painting cannot be stored: {0}")]
    Header(#[from] bottega_score::Error),
}

pub struct Studio {
    library: &'static Library,
    /// None with constraints off, when brushes are always clean (D71).
    kit: Option<Kit>,
    /// Those the painter chose from the kit.
    tubes: Vec<String>,
    header: Header,
    file: PathBuf,
    notes: PathBuf,
    log: Log,
    /// What the file holds.
    text: String,
    /// Marks in the file.
    marks: usize,
    performer: Box<dyn Performer>,
    /// Those the painter named in passages it painted.
    mixes: Mixes,
    /// What the painter last previewed, in full, whether or not it could be.
    previewed: Option<Passage>,
    /// The mixes the last painted passage named, as the painter wrote them.
    named: BTreeMap<String, Recipe>,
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
    /// "grays" takes the color away, to judge lights against darks. "squint"
    /// blurs, to judge the large shapes. Leave out to see it as it is.
    #[serde(rename = "as")]
    pub manner: Option<Manner>,
}

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Manner {
    Grays,
    Squint,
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
    /// Brushes to clean in the meantime, such as ["round-hog 1"]. This takes no
    /// further turn.
    #[serde(default)]
    pub clean: Vec<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Tubes {
    /// The tubes to take, such as ["titanium-white", "ultramarine"].
    pub tubes: Vec<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Clean {
    /// Every brush to clean, such as ["round-hog 1", "round-hog 2"].
    pub brushes: Vec<String>,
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

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Try {
    /// Up to 12 mixes to see, each with its paints and their parts by volume,
    /// such as {"sky": {"titanium-white": 6, "ultramarine": 1}}. They may be
    /// made from one another and from mixes you have painted with.
    pub mixes: BTreeMap<String, Recipe>,
}

/// A painting with a passage at its end, and how things would then stand.
struct Draft {
    text: String,
    /// The passage's own marks, each with the paint it is really made with.
    marks: Vec<(Mark, Shares)>,
    mixes: Mixes,
    brushes: Brushes,
    /// A line for each group that starts in plainly another color than mixed.
    tints: String,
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
    /// file that exists. The kit counts only with constraints on.
    pub fn create(
        file: &Path,
        header: Header,
        library: &'static Library,
        kit: Option<Kit>,
    ) -> Result<Self, OpenError> {
        let performer = performer(&header, library)?;
        let text = new_file(&header, performer.ground());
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
            kit: kit.filter(|_| header.constraints),
            tubes: Vec::new(),
            header,
            file: file.to_owned(),
            notes,
            log,
            text,
            marks: 0,
            performer,
            mixes: Mixes::default(),
            previewed: None,
            named: BTreeMap::new(),
            clock: 0.0,
        })
    }

    /// The mixes named in the last painted passage, those of reused groups too.
    pub fn named(&self) -> &BTreeMap<String, Recipe> {
        &self.named
    }

    pub fn kit(&self) -> Option<&Kit> {
        self.kit.as_ref()
    }

    /// Whether this is a drawing, with pencils in place of brushes and paint.
    fn draws(&self) -> bool {
        self.library.media[&self.header.medium].is_dry()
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

    pub fn performer(&self) -> &dyn Performer {
        &*self.performer
    }

    pub fn library(&self) -> &'static Library {
        self.library
    }

    /// Appends a passage to the painting, all of it or none.
    pub fn paint(&mut self, sent: Sent) -> Result<String, String> {
        let mut passage = sent.in_full(self.previewed.as_ref())?;
        let named = passage.mixes.clone();
        let tidied = passage.tidy();
        let Draft {
            text: grown,
            mixes,
            tints,
            ..
        } = self.with(&passage)?;
        let painting = parse(&grown).map_err(|e| e.to_string())?;
        check_append_only(&self.text, &grown).map_err(|e| e.to_string())?;
        self.store(&grown)?;
        self.text = grown;
        // Performed as read back, so the canvas is the file's and no other.
        let new = &painting.marks[self.marks..];
        for mark in new {
            self.performer.add(mark).map_err(|e| e.to_string())?;
        }
        self.marks = painting.marks.len();
        self.mixes = mixes;
        self.named = named;
        if self.draws() {
            return Ok(format!(
                "Drew {} strokes. The drawing now has {}.{tidied}",
                new.len(),
                self.marks
            ));
        }
        let mixes = self.mixes.names();
        let brushes = self.state(self.performer.brushes());
        Ok(format!(
            "Painted {} strokes at {}. The painting now has {}.{}{tidied}{tints}{brushes}",
            new.len(),
            time(self.clock),
            self.marks,
            mixes.map_or(String::new(), |names| format!(" Your mixes: {names}."))
        ))
    }

    /// What is being made here, in a word.
    pub fn work(&self) -> &'static str {
        if self.draws() { "drawing" } else { "painting" }
    }

    /// The canvas in flat colors with a passage drawn over it, which is not kept.
    pub fn preview(&mut self, sent: Sent) -> Result<(Picture, String), String> {
        let mut passage = sent.in_full(self.previewed.as_ref())?;
        // Kept first, so that one bad stroke does not mean writing it all again.
        self.previewed = Some(passage.clone());
        let last = passage.passage.len().saturating_sub(1);
        let tidied = passage.tidy();
        let draft = self.with(&passage)?;
        let picture = self.performer.draft(&draft.marks, self.clock, LONGEST)?;
        if self.draws() {
            let caption = format!(
                "Flat preview: the sheet as it is now, without light or relief, with the draft on \
                 top. Lines are where they will land and about as dark. The tooth of the paper, \
                 which breaks up light lines, is not shown. Nothing was drawn. {}\nIts groups, 0 to \
                 {last}, can be used again by number, as in {{\"previewed\": [0]}}.{tidied}",
                self.scale(&picture, self.header.width * 1e3)
            );
            return Ok((picture, caption));
        }
        let caption = format!(
            "Flat preview: the canvas as it is now, without light or relief, with the draft on \
             top. Edges are where the draft's paint will land; thin paint and glazes show what lies \
             beneath. Its relief, and paint picked up by a brush, are not shown. A soft brush blurs what \
             is still wet, about as much as it will blend, and drags it onto what is dry. Other strokes without paint are \
             see-through. Nothing was painted. {}\nIts groups, 0 to {last}, can be used \
             again by number, as in {{\"previewed\": [0]}}.{tidied}{}{}",
            self.scale(&picture, self.header.width * 1e3),
            draft.tints,
            match self.kit {
                Some(_) => format!(
                    "\nIf you paint this: {}",
                    kit::state(&draft.brushes, &draft.mixes, self.library)
                ),
                None => String::new(),
            },
        );
        Ok((picture, caption))
    }

    /// Mixes as they look thick, and thin over light and dark. None is kept.
    pub fn mix(&self, mut asked: Try) -> Result<(Picture, String), String> {
        if !(1..=MOST_SWATCHES).contains(&asked.mixes.len()) {
            return Err(format!("name from 1 to {MOST_SWATCHES} mixes"));
        }
        let empty: usize = asked.mixes.values_mut().map(without_empty).sum();
        let tubes = self.tubes()?;
        let mixes = self.mixes.with(&asked.mixes, self.library, tubes)?;
        let mut swatches = Vec::new();
        let mut list = String::new();
        for (index, name) in asked.mixes.keys().enumerate() {
            let paint = BTreeMap::from([(name.clone(), 1.0)]);
            let pigments: Vec<_> = mixes
                .pigments(&paint, self.library, tubes)?
                .into_iter()
                .collect();
            let swatch = self.performer.swatch(&pigments);
            list.push_str(&format!(
                "\n{}. {name}: {} thick; thin, {} over the bare canvas and {} over black",
                index + 1,
                kit::hex(swatch.thick),
                kit::hex(swatch.over_light),
                kit::hex(swatch.over_dark)
            ));
            swatches.push(swatch);
        }
        let caption = format!(
            "Your mixes, numbered in rows of {} from the top left. In each, the upper part is thick paint. \
             The lower part is a very thin film, as a nearly empty brush leaves: on the left over the \
             bare canvas, on the right over black. Nothing was painted or kept.{list}{}",
            view::ACROSS,
            if empty > 0 { LEFT_OUT } else { "" }
        );
        Ok((view::swatches(&swatches), caption))
    }

    pub fn look(&self, look: &Look) -> Result<(Picture, String), String> {
        let name = look.light.as_deref().unwrap_or(STANDARD_LIGHT);
        light(&*self.performer, name)?;
        let area = self.area(look.region)?;
        let picture = self.performer.look(&View {
            light: name,
            area: Some(area),
            longest: Some(LONGEST),
        })?;
        let (picture, manner) = match look.manner {
            None => (picture, ""),
            Some(Manner::Grays) => (picture.grays(), ", in grays"),
            Some(Manner::Squint) => {
                let radius = picture.width.max(picture.height) / SQUINT;
                (
                    picture.blurred(radius as usize),
                    ", blurred as by squinting",
                )
            }
        };
        let cell = self.header.cell * 1e3;
        let caption = format!(
            "The {} under the {name} light{manner}, from [{:.1}, {:.1}] mm. {}",
            self.work(),
            f64::from(area.left) * cell,
            f64::from(area.top) * cell,
            self.scale(&picture, f64::from(area.width) * cell)
        );
        Ok((picture, caption))
    }

    pub fn probe(&self, probe: &Probe) -> Result<String, String> {
        Ok(self.performer.probe(self.area(probe.region)?, self.clock))
    }

    /// Puts tubes on the palette, beside those already there.
    pub fn choose_tubes(&mut self, asked: &Tubes) -> Result<String, String> {
        let kit = self.kit.as_ref().ok_or("there is no such tool")?;
        self.tubes = kit.choose(&self.tubes, &asked.tubes)?;
        let room = match kit.most_tubes.unwrap_or(0) - self.tubes.len() {
            0 => "You can have no more".to_owned(),
            room => format!("There is room for {room} more"),
        };
        Ok(format!(
            "Your tubes: {}. {room}.{}",
            self.tubes.join(", "),
            self.state(self.performer.brushes())
        ))
    }

    /// Cleans brushes, which takes paint time but lays no mark.
    pub fn clean(&mut self, clean: &Clean) -> Result<String, String> {
        let (count, seconds) = self.wash(&clean.brushes)?;
        self.clock += seconds;
        Ok(format!(
            "Cleaned {count}. The paint clock is at {}.{}",
            time(self.clock),
            self.state(self.performer.brushes())
        ))
    }

    /// Cleans brushes where the clock stands. Returns how many, in words, and
    /// how long it takes.
    fn wash(&mut self, names: &[String]) -> Result<(String, f64), String> {
        let kit = self.kit.as_ref().ok_or("brushes are always clean here")?;
        let mut brushes = Vec::new();
        for name in names {
            let brush = kit.brush(name)?;
            if !brushes.contains(&brush) {
                brushes.push(brush);
            }
        }
        if brushes.is_empty() {
            return Err("name at least one brush".to_owned());
        }
        let cleaning = Cleaning {
            after: self.marks,
            brushes,
            start: self.clock,
        };
        let grown = append_cleaning(&self.text, &cleaning);
        check_append_only(&self.text, &grown).map_err(|e| e.to_string())?;
        self.store(&grown)?;
        self.text = grown;
        self.performer.clean(&cleaning).map_err(|e| e.to_string())?;
        let count = cleaning.brushes.len();
        let brushes = if count == 1 { "brush" } else { "brushes" };
        Ok((format!("{count} {brushes}"), CLEANING * count as f64))
    }

    /// Moves the paint clock forward.
    pub fn wait(&mut self, wait: &Wait) -> Result<String, String> {
        if !(wait.minutes > 0.0 && wait.minutes <= LONGEST_WAIT) {
            return Err(format!(
                "minutes must be above 0 and at most {LONGEST_WAIT}, which is a year"
            ));
        }
        let mut seconds = wait.minutes * 60.0;
        let mut cleaned = String::new();
        if !wait.clean.is_empty() {
            let (count, cleaning) = self.wash(&wait.clean)?;
            cleaned = format!("Cleaned {count}. ");
            seconds = seconds.max(cleaning);
        }
        self.clock += seconds;
        let brushes = if cleaned.is_empty() {
            String::new()
        } else {
            self.state(self.performer.brushes())
        };
        Ok(format!(
            "{cleaned}The paint clock is at {}.{brushes}",
            time(self.clock)
        ))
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

    /// The painting with a passage at its end.
    fn with(&self, passage: &Passage) -> Result<Draft, String> {
        let (header, library) = (&self.header, self.library);
        let tubes = self.tubes()?;
        let kit = self.kit.as_ref().zip(tubes);
        let mixes = self.mixes.with(&passage.mixes, library, tubes)?;
        let passage = &passage.filled(header, library, self.kit.as_ref())?;
        let mut marks = passage.marks(header, library, &mixes, kit, self.clock)?;
        let mut brushes = self.performer.brushes().clone();
        let only: Vec<_> = marks.iter().map(|(mark, _)| mark.clone()).collect();
        let paints = kit::tinted(&mut brushes, &only, &[], library, header.cell);
        let colors = paints.iter().zip(&marks).map(|(paint, (mark, preview))| {
            if library.pencils.contains_key(&mark.tool) {
                preview.color
            } else {
                kit::color(paint, library)
            }
        });
        let colors: Vec<_> = colors.collect();

        let mut tints = String::new();
        let mut first = 0;
        for (index, group) in passage.passage.iter().enumerate() {
            if let (Some(&color), Some((_, preview))) = (colors.get(first), marks.get(first))
                && !group.strokes.is_empty()
                && !preview.bare
                && kit::plainly_differ(color, preview.color)
            {
                tints.push_str(&format!(
                    "\npassage[{index}] starts tinted by what was on {}: {}, not the {} you mixed.",
                    group.tool,
                    kit::hex(color),
                    kit::hex(preview.color)
                ));
            }
            first += group.strokes.len();
        }
        for ((_, preview), color) in marks.iter_mut().zip(colors) {
            preview.color = color;
        }
        Ok(Draft {
            text: append(&self.text, &marks),
            marks: only.into_iter().zip(paints).collect(),
            mixes,
            brushes,
            tints,
        })
    }

    /// The tubes the painter has to keep to, if it had to choose some.
    fn tubes(&self) -> Result<Option<&[String]>, String> {
        match self.kit {
            Some(_) if self.draws() => Ok(Some(&[])),
            Some(_) if self.tubes.is_empty() => {
                Err("you have no paint yet; choose your tubes first, with choose_tubes".to_owned())
            }
            Some(_) => Ok(Some(&self.tubes)),
            None => Ok(None),
        }
    }

    /// A line on the brushes, if they are ever dirty.
    fn state(&self, brushes: &Brushes) -> String {
        match self.kit {
            Some(_) => format!("\n{}", kit::state(brushes, &self.mixes, self.library)),
            None => String::new(),
        }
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
            .area(
                grid(&self.header).map_err(|e| e.to_string())?,
                self.header.cell,
            )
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
pub fn time(seconds: f64) -> String {
    let minutes = seconds / 60.0;
    match minutes {
        m if m < 60.0 => format!("{m:.0} min"),
        m if m < 1440.0 => format!("{:.1} h", m / 60.0),
        m => format!("{:.1} days", m / 1440.0),
    }
}
