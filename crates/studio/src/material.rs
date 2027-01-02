//! Physical media, as the studio and the command line see them.

use bottega_engine::{
    Area, Brushes, Library, PerformError, Performance, Picture, Renderer, Shape, Shares, full_load,
    to_bytes, track_width,
};
use bottega_score::{Cleaning, Header, Mark};

use crate::flat::flat;
use crate::kit::{Kit, numbered, pencils};
use crate::passage::names;
use crate::performer::{Described, Performer, PerformerError, View, light};
use crate::server::{CHOOSE, MIX, PREVIEW};
use crate::studio::time;
use crate::view::{Swatch, look};

/// Pressure that painters are told is the lightest touch.
const LIGHTEST: f64 = 0.01;
/// Thickness of a thin film in meters. By eye: at four times this, most mixes
/// already hide what is beneath them.
const THIN: f64 = 5e-6;
/// What thin films are shown over besides the bare canvas.
const DARK: [u8; 3] = [0x1c, 0x1b, 0x1a];

pub struct Material<'a> {
    library: &'a Library,
    header: Header,
    performance: Performance<'a>,
    renderer: Renderer,
}

impl<'a> Material<'a> {
    pub fn new(header: &Header, library: &'a Library) -> Result<Self, PerformerError> {
        Ok(Self {
            library,
            header: header.clone(),
            performance: Performance::new(header, library)?,
            renderer: pollster::block_on(Renderer::new())?,
        })
    }

    /// Whether this is a drawing, with pencils in place of brushes and paint.
    fn draws(&self) -> bool {
        self.library.media[&self.header.medium].is_dry()
    }

    /// The pencils there are, the hardest first, as the tool that draws tells it.
    fn pencils(&self, kit: Option<&Kit>) -> String {
        let pencils = pencils(kit, self.library, &self.header.medium);
        let mut pencils: Vec<_> = pencils
            .into_iter()
            .map(|name| (name, &self.library.pencils[name]))
            .collect();
        pencils.sort_by(|(_, a), (_, b)| b.hardness.total_cmp(&a.hardness));
        let pencils: Vec<String> = pencils
            .iter()
            .map(|(name, pencil)| {
                let [light, full] = [0.25, 1.0].map(|pressure| 100.0 * pencil.covers(pressure));
                format!(
                    "{name} (a line {:.2} mm wide; one pass covers {light:.0}% of the paper at a \
                     pressure of 0.25 and {full:.0}% at 1)",
                    pencil.point * 1e3
                )
            })
            .collect();
        format!(
            "The sheet is {:.0} x {:.0} mm. Pencils, from hard to soft: {}.",
            self.header.width * 1e3,
            self.header.height * 1e3,
            pencils.join(", ")
        )
    }

    /// What the painter is told of a tool when it draws. Nothing dries, and there is
    /// nothing to mix or to clean.
    fn describe_drawing(&self, tool: &str, kit: Option<&Kit>) -> Option<Described> {
        const PAINT: &[&str] = &["mixes", "pigments", "load", "blend", "paints"];
        let (text, without) = match tool {
            "paint" => (
                format!(
                    "Draw a passage: any number of strokes, in order. It cannot be undone, and \
                     there is no eraser. If any stroke is invalid, none are drawn. {}",
                    self.pencils(kit)
                ),
                PAINT,
            ),
            PREVIEW => (
                "See the sheet with a draft passage on top, without drawing it: a quick way to \
                 check that lines land where you mean them to. It is free and costs no turn. \
                 Takes the same passage as paint."
                    .to_owned(),
                PAINT,
            ),
            "look" => (
                format!(
                    "See the drawing as it stands, or a part of it up close. It can be blurred as \
                     by squinting. Lights: {}. The sheen light is placed so that graphite \
                     shines, as when you tilt a sheet.",
                    self.lights().join(", ")
                ),
                &[][..],
            ),
            "probe" => (
                "Measure a region: how much of the paper graphite covers, how dark it is and how \
                 deep the pencil has pressed it."
                    .to_owned(),
                &[][..],
            ),
            _ => return None,
        };
        Some(Described { text, without })
    }

    /// What a part of a drawing measures.
    fn probe_drawing(&self, area: Area) -> String {
        let canvas = self.performance.canvas();
        let (mut covered, mut most, mut deepest) = (0.0, 0.0_f32, 0.0_f32);
        let mut light = [0.0_f64; 3];
        for row in area.top..area.top + area.height {
            for column in area.left..area.left + area.width {
                let index = row as usize * canvas.columns + column as usize;
                covered += f64::from(canvas.covered(index));
                most = most.max(canvas.covered(index));
                deepest = deepest.max(canvas.dented(index));
                for (sum, band) in light.iter_mut().zip(canvas.color(index)) {
                    *sum += f64::from(band);
                }
            }
        }
        let cells = f64::from(area.width) * f64::from(area.height);
        let [r, g, b] = to_bytes(light.map(|sum| (sum / cells) as f32));
        format!(
            "Covered with graphite: {:.1}% on average, {:.0}% at the darkest point.\n\
             Average color, before lighting: #{r:02x}{g:02x}{b:02x}.\n\
             Deepest groove: {:.0} micrometers.",
            covered / cells * 100.0,
            most * 100.0,
            deepest * 1e6
        )
    }

    /// What a painter may hold and mix, as the tool that paints tells it.
    fn materials(&self, kit: Option<&Kit>) -> String {
        let library = self.library;
        let brushes: Vec<String> = library
            .tools
            .iter()
            .filter_map(|(name, tool)| {
                let name = match kit {
                    Some(kit) => numbered(name, *kit.brushes.get(name)?),
                    None => name.clone(),
                };
                Some(format!(
                    "{name} ({}, {} mm wide pressed fully, {:.1} mm at the lightest touch; a load \
                 of {:.0} microliters starts a stroke about 0.1 mm thick)",
                    match tool.shape {
                        _ if tool.stirs > 0.0 =>
                            "soft and round, for blending without paint of its own",
                        Shape::Round => "round",
                        Shape::Flat => "flat",
                    },
                    tool.width * 1e3,
                    track_width(tool, LIGHTEST) * 1e3,
                    full_load(tool) * 1e9,
                ))
            })
            .collect();
        let dirty = if kit.is_some() {
            " Name one brush by its number, such as \"round-hog 2\". Brushes stay dirty: a new \
         color on a used brush is tinted by what is left of the old one, until it is used up \
         or the brush is cleaned. Results say what is on each brush."
        } else {
            ""
        };
        format!(
            "The canvas is {:.0} x {:.0} mm. Tools: {}. Pigments: {}. The paint thins as the \
         brush empties.{dirty}",
            self.header.width * 1e3,
            self.header.height * 1e3,
            brushes.join(", "),
            match kit {
                Some(_) => format!("the tubes you took with {CHOOSE}, and {}", liquids(library)),
                None => names(&library.pigments),
            },
        )
    }
}

impl Performer for Material<'_> {
    fn add(&mut self, mark: &Mark) -> Result<(), PerformError> {
        self.performance.add(mark)
    }

    fn clean(&mut self, cleaning: &Cleaning) -> Result<(), PerformError> {
        self.performance.clean(cleaning)
    }

    fn brushes(&self) -> &Brushes {
        self.performance.brushes()
    }

    fn lights(&self) -> Vec<&str> {
        let lights = self.library.lights.iter();
        lights
            .filter(|(_, light)| self.draws() || !light.drawings)
            .map(|(name, _)| name.as_str())
            .collect()
    }

    fn look(&self, view: &View) -> Result<Picture, String> {
        light(self, view.light)?;
        look(
            &self.renderer,
            self.performance.canvas(),
            &self.library.media[&self.header.medium],
            &self.library.lights[view.light],
            view.area,
            view.longest,
        )
        .map_err(|e| e.to_string())
    }

    fn device(&self) -> &str {
        &self.renderer.device_name
    }

    fn draft(&self, marks: &[(Mark, Shares)], now: f64, longest: u32) -> Result<Picture, String> {
        flat(self.performance.canvas(), now, marks, self.library, longest)
    }

    fn draft_description(&self) -> &'static str {
        if self.draws() {
            "Flat preview: the sheet as it is now, without light or relief, with the draft on \
                 top. Lines are where they will land and about as dark. The tooth of the paper, \
                 which breaks up light lines, is not shown. Nothing was drawn."
        } else {
            "Flat preview: the canvas as it is now, without light or relief, with the draft on \
             top. Edges are where the draft's paint will land; thin paint and glazes show what lies \
             beneath. Its relief, and paint picked up by a brush, are not shown. A soft brush blurs what \
             is still wet, about as much as it will blend, and drags it onto what is dry. Other strokes without paint are \
             see-through. Nothing was painted."
        }
    }

    fn probe(&self, area: Area, now: f64) -> String {
        if self.draws() {
            return self.probe_drawing(area);
        }
        let canvas = self.performance.canvas();
        let (mut total, mut most, mut painted) = (0.0, 0.0_f64, 0_usize);
        let (mut wet, mut set) = (0_usize, 0_usize);
        let mut light = [0.0_f64; 3];
        for row in area.top..area.top + area.height {
            for column in area.left..area.left + area.width {
                let index = row as usize * canvas.columns + column as usize;
                let thickness = f64::from(canvas.thickness(index));
                total += thickness;
                most = most.max(thickness);
                if let Some(wetness) = canvas.wetness(index, now) {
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
        format!(
            "Paint thickness: {:.0} micrometers on average, {:.0} at most.\n\
             Covered with paint: {:.0}%.\n\
             Average color, before lighting: #{r:02x}{g:02x}{b:02x}.\n\
             Wetness: {wetness}.\n\
             Paint clock: {}.",
            total / cells * 1e6,
            most * 1e6,
            painted as f64 / cells * 100.0,
            time(now)
        )
    }

    fn ground(&self) -> [u8; 3] {
        self.library.surfaces[&self.header.support].color.srgb
    }

    fn swatch(&self, pigments: &[(String, f64)]) -> Swatch {
        let thin = |backing| self.library.film_color(pigments, THIN, backing);
        Swatch {
            thick: self.library.mixture_color(pigments),
            over_light: thin(self.ground()),
            over_dark: thin(DARK),
        }
    }

    fn instructions(&self, turns: u32, kit: Option<&Kit>) -> String {
        let header = &self.header;
        if self.draws() {
            return format!(
                "A drawing studio with simulated {} pencils on a {:.0} x {:.0} mm sheet of {}. \
                 Places are in millimeters from the top left corner. What is drawn stays: there \
                 is no undo. You have {turns} turns. Every call to a tool is one, except preview \
                 and note, which are free. You may finish at any time.",
                header.medium,
                header.width * 1e3,
                header.height * 1e3,
                header.support
            );
        }
        format!(
            "A painting studio with simulated {} paint on a {:.0} x {:.0} mm {}. Places are in \
         millimeters from the top left corner. Paint stays once it is down: there is no undo. \
         You have {turns} turns. Every call to a tool is one, except preview, mix and \
         note, which are free. You may finish at any time.{}",
            header.medium,
            header.width * 1e3,
            header.height * 1e3,
            header.support,
            match kit {
                Some(_) => " Choose your tubes of paint before you preview or paint.",
                None => {
                    " Paint does not dry: each group of strokes covers what is beneath it, or blends \
                 with it if you say so."
                }
            },
        )
    }

    fn describe(&self, tool: &str, kit: Option<&Kit>) -> Option<Described> {
        // Only a pencil goes along a ruler.
        const DRAWN: &[&str] = &["ruled"];
        if self.draws() {
            return self.describe_drawing(tool, kit);
        }
        let text = match tool {
            "paint" => format!(
                "Paint a passage: any number of strokes, in order. It cannot be undone. If any \
                 stroke is invalid, none are painted. {}",
                self.materials(kit)
            ),
            PREVIEW => "See the canvas in flat colors with a draft passage on top, without \
                        painting it: a quick way to check that shapes and edges land where you \
                        mean them to. It is free and costs no turn. Takes the same passage as \
                        paint."
                .to_owned(),
            MIX => "See mixes before you paint with them: each thick, and as a thin film over \
                    the bare canvas and over black, with its colors in numbers. Costs no turn \
                    and keeps nothing."
                .to_owned(),
            "look" => format!(
                "See the painting as it stands, with the relief of its paint, or a part of it \
                 up close. It can be shown in grays, or blurred as by squinting. Lights: {}.",
                self.lights().join(", ")
            ),
            "probe" => "Measure the paint in a region: thickness, cover, color and how wet it is."
                .to_owned(),
            "wait" => {
                let text = if self.header.constraints {
                    "Let time pass on the paint clock, so that paint dries. Painting itself \
                     takes no time. Paint as thick as a full brush lays it blends fully for \
                     about a day and can be painted over cleanly after two; half as thick, in \
                     about two thirds of that time. Name brushes in clean to have them cleaned \
                     in the meantime, in the same turn."
                } else {
                    "Let time pass on the paint clock. Paint does not dry here, so it changes \
                     nothing."
                };
                // Without a kit, brushes are always clean.
                let without: &[&str] = if kit.is_some() { &[] } else { &["clean"] };
                return Some(Described {
                    text: text.to_owned(),
                    without,
                });
            }
            CHOOSE | "clean" => return supplies(self.library, tool, kit),
            _ => return None,
        };
        let without = match tool {
            "paint" | PREVIEW => DRAWN,
            _ => &[],
        };
        Some(Described { text, without })
    }
}

/// Tubes and cleaning are shared by the media that use brushes.
pub(crate) fn supplies(library: &Library, tool: &str, kit: Option<&Kit>) -> Option<Described> {
    let text = match tool {
        CHOOSE => {
            let kit = kit?;
            format!(
                "Choose the tubes of paint you will work with, before you preview or paint. \
                     There are {}. You may have {} in all, white included, and mix every color \
                     from them; they do not run out. While you have room, calling this again \
                     adds more. A tube cannot be given back. To thin paint you always have {}, \
                     which is not a tube.",
                kit.tubes.join(", "),
                kit.most_tubes?,
                liquids(library)
            )
        }
        "clean" => {
            kit?;
            "Clean brushes, as many as you name in one call, so that the next color on them \
                 is pure."
                .to_owned()
        }
        _ => return None,
    };
    Some(text.into())
}

/// What thins paint, which every painter has.
pub(crate) fn liquids(library: &Library) -> String {
    let all = library.pigments.iter().filter(|(_, p)| p.is_liquid());
    all.map(|(name, _)| name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}
