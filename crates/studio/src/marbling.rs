//! A paper print of the ink floating on a bath, for the studio and the CLI.

use std::sync::OnceLock;

use bottega_engine::{
    Area, Bath, Brushes, Library, Light, PerformError, Picture, STANDARD_LIGHT, Shares, full_load,
    to_bytes,
};
use bottega_score::{Cleaning, Header, Mark, micrometers};

use crate::kit::{Kit, hex, numbered};
use crate::material::{liquids, supplies};
use crate::passage::names;
use crate::performer::{Described, Performer, View, light};
use crate::server::{CHOOSE, MIX, PREVIEW};
use crate::view::Swatch;

pub(crate) struct Marbled<'a> {
    library: &'a Library,
    bath: Bath<'a>,
    sheet: [f64; 2],
    standard: OnceLock<Picture>,
}

impl<'a> Marbled<'a> {
    pub fn new(header: &Header, library: &'a Library) -> Result<Self, PerformError> {
        Ok(Self {
            library,
            bath: Bath::new(header, library)?,
            sheet: [header.width, header.height],
            standard: OnceLock::new(),
        })
    }

    fn standard_light(&self) -> Result<&Light, String> {
        light(self, STANDARD_LIGHT)?;
        Ok(&self.library.lights[STANDARD_LIGHT])
    }

    fn print(&self) -> Result<&Picture, String> {
        let light = self.standard_light()?;
        Ok(self.standard.get_or_init(|| self.bath.render(light)))
    }

    fn tools(&self, kit: Option<&Kit>) -> String {
        let brushes = self
            .library
            .tools
            .iter()
            .filter_map(|(name, tool)| {
                let name = match kit {
                    Some(kit) => numbered(name, *kit.brushes.get(name)?),
                    None => name.clone(),
                };
                Some(format!(
                    "{name} ({:.0} microliters when full)",
                    full_load(tool) * 1e9
                ))
            })
            .collect::<Vec<_>>();
        let inks = match kit {
            Some(_) => format!("your chosen tubes and {}", liquids(self.library)),
            None => names(&self.library.pigments),
        };
        format!(
            "Brushes available are {}. Mix ink from {inks}.",
            brushes.join(", ")
        )
    }
}

impl Performer for Marbled<'_> {
    fn add(&mut self, mark: &Mark) -> Result<(), PerformError> {
        self.bath.add(mark)?;
        self.standard.take();
        Ok(())
    }

    fn clean(&mut self, cleaning: &Cleaning) -> Result<(), PerformError> {
        self.bath.clean(cleaning)
    }

    fn brushes(&self) -> &Brushes {
        self.bath.brushes()
    }

    fn lights(&self) -> Vec<&str> {
        self.library
            .lights
            .iter()
            .filter(|(_, light)| !light.drawings)
            .map(|(name, _)| name.as_str())
            .collect()
    }

    fn look(&self, view: &View) -> Result<Picture, String> {
        let part = if view.light == STANDARD_LIGHT {
            let picture = self.print()?;
            match view.area {
                Some(area) => picture.crop(area),
                None => picture.clone(),
            }
        } else {
            light(self, view.light)?;
            let picture = self.bath.render(&self.library.lights[view.light]);
            match view.area {
                Some(area) => picture.crop(area),
                None => picture,
            }
        };
        Ok(match view.longest {
            Some(longest) => part.fit(longest),
            None => part,
        })
    }

    fn device(&self) -> &str {
        "CPU (marbling)"
    }

    fn draft(&self, marks: &[(Mark, Shares)], _: f64, longest: u32) -> Result<Picture, String> {
        let mut draft = self.bath.clone();
        for (mark, _) in marks {
            // A shift smaller than one cell can change a fine vein. Follow
            // the saved path exactly, including the file's coordinate rounding.
            let mut mark = mark.clone();
            mark.path = micrometers(&mark.path);
            draft.add(&mark).map_err(|e| e.to_string())?;
        }
        Ok(draft.render(self.standard_light()?).fit(longest))
    }

    fn draft_description(&self) -> &'static str {
        "A trial print under standard light. The bath and brushes are unchanged."
    }

    fn probe(&self, area: Area, _: f64) -> String {
        let picture = match self.print() {
            Ok(picture) => picture,
            Err(problem) => return problem,
        };
        let mut sums = [0_u64; 3];
        for y in area.top..area.top + area.height {
            let start = (y * picture.width + area.left) as usize * 4;
            for pixel in picture.rgba[start..][..area.width as usize * 4]
                .as_chunks::<4>()
                .0
            {
                for (sum, &byte) in sums.iter_mut().zip(pixel) {
                    *sum += u64::from(byte);
                }
            }
        }
        let n = u64::from(area.width) * u64::from(area.height);
        let mean = sums.map(|sum| ((sum + n / 2) / n) as u8);
        format!(
            "Average color of the print under standard light (sRGB) is {}.",
            hex(mean)
        )
    }

    fn ground(&self) -> [u8; 3] {
        self.bath.config().paper.srgb
    }

    fn swatch(&self, pigments: &[(String, f64)]) -> Swatch {
        let config = self.bath.config();
        let ink = config.mixture(pigments, self.library);
        let thin = |backing: [f32; 3]| {
            to_bytes(std::array::from_fn(|i| 0.25 * ink[i] + 0.75 * backing[i]))
        };
        Swatch {
            thick: to_bytes(ink),
            over_light: thin(config.paper.linear),
            over_dark: thin([0.0; 3]),
        }
    }

    fn instructions(&self, turns: u32, kit: Option<&Kit>) -> String {
        let [width, height] = self.sheet.map(|x| x * 1e3);
        let choose = if kit.is_some() {
            " Choose tubes first. Clean numbered brushes before combing."
        } else {
            ""
        };
        format!(
            "Make a marbled print on a {width} x {height} mm sheet. Positions are in millimeters \
             from the top left. New drops push the floating ink aside. Each pass stays in the \
             bath. You have {turns} turns. Preview, mix and note are free.{choose}"
        )
    }

    fn describe(&self, tool: &str, kit: Option<&Kit>) -> Option<Described> {
        let text = match tool {
            "paint" => format!(
                "Float ink and draw through it, in order. A loaded point makes one drop. \
                 Load and pressure control its area. A loaded path scatters drops and trails \
                 a tip through them. An empty tool draws through existing ink. Sweep an empty \
                 flat-hog edge to edge to comb at {:.2} mm spacing, or a large-soft-blender \
                 to rake at {:.2} mm. Use low pressure for a gentler pull. {}",
                self.bath.config().comb_pitch * 1e3,
                self.bath.config().rake_pitch * 1e3,
                self.tools(kit)
            ),
            PREVIEW => "See a trial print of this passage without changing the bath. Free.".to_owned(),
            MIX => "See each mixed ink at full strength and at quarter coverage over paper and black. Free.".to_owned(),
            "look" => format!("See a print of the bath or a close-up. Available lights are {}.", self.lights().join(", ")),
            "probe" => "Measure the average sRGB color of a region of the print.".to_owned(),
            "wait" => "Advance the clock. The ink on the bath stays still.".to_owned(),
            CHOOSE | "clean" => return supplies(self.library, tool, kit),
            _ => return None,
        };
        let without: &[&str] = match tool {
            "paint" | PREVIEW => &["blend", "ruled"],
            "wait" if kit.is_none() => &["clean"],
            _ => &[],
        };
        Some(Described { text, without })
    }
}
