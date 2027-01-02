//! One painting being worked on: its file, its canvas and its clock.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use bottega_engine::{
    Animation, Brushes, Library, Medium, Model, PerformError, Performance, Picture, RenderError,
    Renderer, STANDARD_LIGHT, Shares, grid, to_bytes,
};
use bottega_score::{
    Cleaning, Header, Mark, append, append_cleaning, check_append_only, new_file, parse,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::flat::flat;
use crate::kit::{self, Kit};
use crate::log::{Call, Log, notes_path};
use crate::mixes::{Mixes, Recipe};
use crate::passage::{LEFT_OUT, NO_PAINT, Passage, Sent, names, without_empty};
use crate::view::{self, Region, Swatch};

/// Longest side of a picture the painter is shown, in pixels.
const LONGEST: u32 = 1200;
/// Time it takes to clean one brush, in seconds of paint time. By eye.
const CLEANING: f64 = 60.0;
/// The share of a picture's longer side that squinting blurs each way. By eye.
const SQUINT: u32 = 60;
/// Mixes shown in one picture.
const MOST_SWATCHES: usize = 12;
/// Thickness of a thin film in meters. By eye: at four times this, most mixes
/// already hide what is beneath them.
const THIN: f64 = 5e-6;
/// What thin films are shown over besides the bare canvas.
const DARK: [u8; 3] = [0x1c, 0x1b, 0x1a];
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
    medium: &'static Medium,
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
    performance: Work,
    /// Those the painter named in passages it painted.
    mixes: Mixes,
    /// What the painter last previewed, in full, whether or not it could be.
    previewed: Option<Passage>,
    /// The mixes the last painted passage named, as the painter wrote them.
    named: BTreeMap<String, Recipe>,
    /// The paint clock, in seconds.
    clock: f64,
}

/// Oil can be laid incrementally. For animation, even the last stroke can
/// change the first one. Keep the brushes and perform the whole score on demand.
enum Work {
    Oil {
        performance: Box<Performance<'static>>,
        renderer: Renderer,
    },
    Animated(Field),
}

/// Reuse the paths or waves for every look and probe until a mark is added.
#[derive(Default)]
struct Field {
    brushes: Brushes,
    prepared: OnceLock<Result<Animation, String>>,
}

impl Field {
    fn current(&self, studio: &Studio) -> Result<&Animation, String> {
        self.prepared
            .get_or_init(|| studio.animation(&studio.text))
            .as_ref()
            .map_err(Clone::clone)
    }
}

impl Work {
    fn brushes(&self) -> &Brushes {
        match self {
            Self::Oil { performance, .. } => performance.brushes(),
            Self::Animated(field) => &field.brushes,
        }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Look {
    /// Name of a light. Leave out for the standard one.
    pub light: Option<String>,
    /// Position in the animation loop from 0 to 1. Leave out for the initial frame.
    pub phase: Option<f64>,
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
        let surface = library.surface(&header)?;
        let medium = library.medium(&header)?;
        let (performance, ground) = match &medium.model {
            Model::Oil(_) => (
                Work::Oil {
                    performance: Box::new(Performance::new(&header, library)?),
                    renderer: pollster::block_on(Renderer::new())?,
                },
                surface.color.srgb,
            ),
            Model::Plasma(plasma) => {
                grid(&header)?;
                (Work::Animated(Field::default()), plasma.background.srgb)
            }
            Model::Diffraction(waves) => {
                grid(&header)?;
                (Work::Animated(Field::default()), waves.background.srgb)
            }
        };
        let text = new_file(&header, ground);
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
            medium,
            kit: kit.filter(|_| header.constraints),
            tubes: Vec::new(),
            header,
            file: file.to_owned(),
            notes,
            log,
            text,
            marks: 0,
            performance,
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

    pub(crate) fn is_animated(&self) -> bool {
        matches!(self.performance, Work::Animated(_))
    }

    pub(crate) fn is_diffraction(&self) -> bool {
        matches!(self.medium.model, Model::Diffraction(_))
    }

    fn animation(&self, text: &str) -> Result<Animation, String> {
        let painting = parse(text).map_err(|e| e.to_string())?;
        Animation::perform(&painting, self.library).map_err(|e| e.to_string())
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
            match &mut self.performance {
                Work::Oil { performance, .. } => {
                    performance.add(mark).map_err(|e| e.to_string())?
                }
                Work::Animated(field) => {
                    field.prepared.take();
                    field
                        .brushes
                        .take(mark, &self.library.tools[&mark.tool], self.header.cell);
                }
            }
        }
        self.marks = painting.marks.len();
        self.mixes = mixes;
        self.named = named;
        let mixes = self.mixes.names();
        let brushes = self.state(self.performance.brushes());
        Ok(format!(
            "Painted {} strokes at {}. The painting now has {}.{}{tidied}{tints}{brushes}",
            new.len(),
            time(self.clock),
            self.marks,
            mixes.map_or(String::new(), |names| format!(" Your mixes: {names}."))
        ))
    }

    /// Try a draft without committing it. Oil uses a flat preview and
    /// animated media show the full score at phase zero.
    pub fn preview(&mut self, sent: Sent) -> Result<(Picture, String), String> {
        let mut passage = sent.in_full(self.previewed.as_ref())?;
        // Kept first, so that one bad stroke does not mean writing it all again.
        self.previewed = Some(passage.clone());
        let last = passage.passage.len().saturating_sub(1);
        let tidied = passage.tidy();
        let draft = self.with(&passage)?;
        let (picture, description) = match &self.performance {
            Work::Oil { performance, .. } => (
                flat(
                    performance.canvas(),
                    self.clock,
                    &draft.marks,
                    self.library,
                    LONGEST,
                )?,
                "Flat preview: the canvas as it is now, without light or relief, with the draft on \
                 top. Edges are where the draft's paint will land; thin paint and glazes show what lies \
                 beneath. Its relief, and paint picked up by a brush, are not shown. A soft brush blurs what \
                 is still wet, about as much as it will blend. Other strokes without paint are \
                 see-through.",
            ),
            Work::Animated(_) => (
                self.animation(&draft.text)?.frame(0.0).fit(LONGEST),
                if self.is_diffraction() {
                    "Diffraction preview at phase 0 with the draft's interference included."
                } else {
                    "Plasma preview at phase 0 with the draft's currents included."
                },
            ),
        };
        let caption = format!(
            "{description} Nothing was painted. {}\nIts groups, 0 to {last}, can be used \
             again by number, as in {{\"previewed\": [0]}}.{tidied}{}{}",
            self.scale(&picture, self.header.width * 1e3),
            draft.tints,
            match self.kit {
                Some(_) => format!(
                    "\nIf you paint this: {}",
                    kit::state(
                        &draft.brushes,
                        &draft.mixes,
                        self.library,
                        &self.medium.model
                    )
                ),
                None => String::new(),
            },
        );
        Ok((picture, caption))
    }

    /// Compare mixes as layers of oil or as light at three intensities.
    pub fn mix(&self, mut asked: Try) -> Result<(Picture, String), String> {
        if !(1..=MOST_SWATCHES).contains(&asked.mixes.len()) {
            return Err(format!("name from 1 to {MOST_SWATCHES} mixes"));
        }
        let empty: usize = asked.mixes.values_mut().map(without_empty).sum();
        let tubes = self.tubes()?;
        let mixes = self.mixes.with(&asked.mixes, self.library, tubes)?;
        let ground = self.library.surfaces[&self.header.support].color.srgb;
        let mut swatches = Vec::new();
        let mut list = String::new();
        for (index, name) in asked.mixes.keys().enumerate() {
            let paint = BTreeMap::from([(name.clone(), 1.0)]);
            let pigments: Vec<_> = mixes
                .pigments(&paint, self.library, tubes)?
                .into_iter()
                .collect();
            let light = |color: [f32; 3]| Swatch {
                thick: to_bytes(color),
                over_light: to_bytes(color.map(|v| v * 0.2)),
                over_dark: to_bytes(color.map(|v| v * 3.0)),
            };
            let swatch = match &self.medium.model {
                Model::Oil(_) => Swatch {
                    thick: self.library.mixture_color(&pigments),
                    over_light: self.library.film_color(&pigments, THIN, ground),
                    over_dark: self.library.film_color(&pigments, THIN, DARK),
                },
                Model::Plasma(plasma) => light(plasma.mixture(&pigments, self.library)),
                Model::Diffraction(waves) => light(waves.mixture(&pigments, self.library)),
            };
            let [a, b, c] = [swatch.thick, swatch.over_light, swatch.over_dark].map(kit::hex);
            let colors = if self.is_animated() {
                format!("{a} mean emission, {b} dim, {c} bright")
            } else {
                format!("{a} thick; thin, {b} over the bare canvas and {c} over black")
            };
            list.push_str(&format!("\n{}. {name}: {colors}", index + 1));
            swatches.push(swatch);
        }
        let description = if self.is_diffraction() {
            "The aperture colors before interference, with dim and bright versions below."
        } else if self.is_animated() {
            "Mean emitted light above, dim and bright below. Individual particles keep their own colors."
        } else {
            "In each, the upper part is thick paint. The lower part is a very thin film, as a nearly \
             empty brush leaves: on the left over the bare canvas, on the right over black."
        };
        let caption = format!(
            "Your mixes, numbered in rows of {} from the top left. {description} Nothing was painted or kept.{list}{}",
            view::ACROSS,
            if empty > 0 { LEFT_OUT } else { "" }
        );
        Ok((view::swatches(&swatches), caption))
    }

    pub fn look(&self, look: &Look) -> Result<(Picture, String), String> {
        let area = self.area(look.region)?;
        let (picture, description) = match &self.performance {
            Work::Oil {
                performance,
                renderer,
            } => {
                if look.phase.is_some() {
                    return Err("phase is only for animated media".to_owned());
                }
                let name = look.light.as_deref().unwrap_or(STANDARD_LIGHT);
                let lights = &self.library.lights;
                let light = lights.get(name).ok_or_else(|| {
                    format!(
                        "there is no light named {name}; there are {}",
                        names(lights)
                    )
                })?;
                let picture = view::look(
                    renderer,
                    performance.canvas(),
                    self.medium,
                    light,
                    Some(area),
                    Some(LONGEST),
                )
                .map_err(|e| e.to_string())?;
                (picture, format!("The painting under the {name} light"))
            }
            Work::Animated(field) => {
                if look.light.is_some() {
                    return Err("this medium emits its own light, so leave out light".to_owned());
                }
                let phase = look.phase.unwrap_or_default();
                if !(0.0..=1.0).contains(&phase) {
                    return Err("phase must be between 0 and 1".to_owned());
                }
                let picture = field.current(self)?.view(phase, Some(area), Some(LONGEST));
                let name = if self.is_diffraction() {
                    "Diffraction"
                } else {
                    "Plasma"
                };
                (picture, format!("{name} at phase {phase}"))
            }
        };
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
            "{description}{manner}, from [{:.1}, {:.1}] mm. {}",
            f64::from(area.left) * cell,
            f64::from(area.top) * cell,
            self.scale(&picture, f64::from(area.width) * cell)
        );
        Ok((picture, caption))
    }

    pub fn probe(&self, probe: &Probe) -> Result<String, String> {
        let area = self.area(probe.region)?;
        let canvas = match &self.performance {
            Work::Oil { performance, .. } => performance.canvas(),
            Work::Animated(field) => {
                let picture = field.current(self)?.view(0.0, Some(area), None);
                let pixels = picture.rgba.as_chunks::<4>().0;
                let bright = pixels
                    .iter()
                    .filter(|p| p[..3].iter().any(|&v| v >= 128))
                    .count();
                let percent = 100.0 * bright as f64 / pixels.len() as f64;
                let mean = picture.fit(1);
                let (medium, feature) = if self.is_diffraction() {
                    ("Diffraction", "fringes")
                } else {
                    ("Plasma", "trails")
                };
                return Ok(format!(
                    "{medium} at phase 0. Bright {feature} (any channel at least 128) cover {percent:.1}%. \
                     Average color: #{:02x}{:02x}{:02x}. Paint clock: {}.",
                    mean.rgba[0],
                    mean.rgba[1],
                    mean.rgba[2],
                    time(self.clock),
                ));
            }
        };
        let (mut total, mut most, mut painted) = (0.0, 0.0_f64, 0_usize);
        let (mut wet, mut set) = (0_usize, 0_usize);
        let mut light = [0.0_f64; 3];
        for row in area.top..area.top + area.height {
            for column in area.left..area.left + area.width {
                let index = row as usize * canvas.columns + column as usize;
                let thickness = f64::from(canvas.thickness(index));
                total += thickness;
                most = most.max(thickness);
                if let Some(wetness) = canvas.wetness(index, self.clock) {
                    painted += 1;
                    wet += usize::from(wetness >= 1.0);
                    set += usize::from(wetness <= 0.0);
                }
                for (sum, band) in light.iter_mut().zip(canvas.color(index)) {
                    *sum += f64::from(band);
                }
            }
        }
        let cells = f64::from(area.width) * f64::from(area.height);
        let [r, g, b] = to_bytes(light.map(|sum| (sum / cells) as f32));
        let share = |cells: usize| cells as f64 / painted.max(1) as f64 * 100.0;
        let wetness = if !self.header.constraints {
            "paint does not dry here; each group of strokes blends or covers, as you say".to_owned()
        } else if painted == 0 {
            "there is no paint".to_owned()
        } else {
            format!(
                "{:.0}% of the paint on top is wet and blends, {:.0}% is setting and blends \
                 less, {:.0}% is set and can be painted over cleanly",
                share(wet),
                share(painted - wet - set),
                share(set)
            )
        };
        Ok(format!(
            "Paint thickness: {:.0} micrometers on average, {:.0} at most.\n\
             Covered with paint: {:.0}%.\n\
             Average color, before lighting: #{r:02x}{g:02x}{b:02x}.\n\
             Wetness: {wetness}.\n\
             Paint clock: {}.",
            total / cells * 1e6,
            most * 1e6,
            painted as f64 / cells * 100.0,
            time(self.clock)
        ))
    }

    /// Puts tubes on the palette, beside those already there.
    pub fn choose_tubes(&mut self, asked: &Tubes) -> Result<String, String> {
        let kit = self.kit.as_ref().ok_or("there is no such tool")?;
        self.tubes = kit.choose(&self.tubes, &asked.tubes)?;
        let room = match kit.most_tubes - self.tubes.len() {
            0 => "You can have no more".to_owned(),
            room => format!("There is room for {room} more"),
        };
        Ok(format!(
            "Your tubes: {}. {room}.{}",
            self.tubes.join(", "),
            self.state(self.performance.brushes())
        ))
    }

    /// Cleans brushes, which takes paint time but lays no mark.
    pub fn clean(&mut self, clean: &Clean) -> Result<String, String> {
        let (count, seconds) = self.wash(&clean.brushes)?;
        self.clock += seconds;
        Ok(format!(
            "Cleaned {count}. The paint clock is at {}.{}",
            time(self.clock),
            self.state(self.performance.brushes())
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
        match &mut self.performance {
            Work::Oil { performance, .. } => {
                performance.clean(&cleaning).map_err(|e| e.to_string())?
            }
            Work::Animated(field) => field.brushes.clean(&cleaning),
        }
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
            self.state(self.performance.brushes())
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
        let mut brushes = self.performance.brushes().clone();
        let only: Vec<_> = marks.iter().map(|(mark, _)| mark.clone()).collect();
        let paints = kit::tinted(&mut brushes, &only, &[], library, header.cell);
        let colors: Vec<_> = paints
            .iter()
            .map(|paint| {
                if paint.is_empty() {
                    NO_PAINT
                } else {
                    self.medium.model.preview_color(paint, library)
                }
            })
            .collect();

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
            Some(_) => format!(
                "\n{}",
                kit::state(brushes, &self.mixes, self.library, &self.medium.model)
            ),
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
            .on_grid(
                self.header.cell,
                grid(&self.header).map_err(|e| e.to_string())?,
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
fn time(seconds: f64) -> String {
    let minutes = seconds / 60.0;
    match minutes {
        m if m < 60.0 => format!("{m:.0} min"),
        m if m < 1440.0 => format!("{:.1} h", m / 60.0),
        m => format!("{:.1} days", m / 1440.0),
    }
}
