//! Shared interpretation of the score for media that emit their own light.
//! Both see the same tools, charges, cleanings and paths. They disagree about
//! what travels away from a path.

use std::collections::BTreeMap;

use bottega_score::{Mark, Painting};

use crate::config::Color;
use crate::noise::mix;
use crate::optics::Band;
use crate::perform::{Route, left_on_tool};
use crate::{
    Area, Brushes, Diffraction, Library, Model, Particles, PerformError, Picture, Plasma, Tool,
    Waves, full_load,
};

/// A prepared loop. Its frames can be requested in any order.
pub enum Animation {
    Plasma(Particles),
    Diffraction(Waves),
}

impl Animation {
    pub fn perform(painting: &Painting, library: &Library) -> Result<Self, PerformError> {
        match &library.medium(&painting.header)?.model {
            Model::Plasma(_) => Particles::perform(painting, library).map(Self::Plasma),
            Model::Diffraction(_) => Waves::perform(painting, library).map(Self::Diffraction),
            Model::Oil(_) => Err(PerformError::WrongModel(
                painting.header.medium.clone(),
                "animation",
            )),
        }
    }

    /// Phase 1 is phase 0 of the next loop.
    pub fn frame(&self, phase: f64) -> Picture {
        match self {
            Self::Plasma(particles) => particles.frame(phase),
            Self::Diffraction(waves) => waves.frame(phase),
        }
    }

    /// Like viewing the complete frame, but a detail of a wave field
    /// can be sampled directly, even for a very large score.
    pub fn view(&self, phase: f64, area: Option<Area>, longest: Option<u32>) -> Picture {
        match (self, area) {
            (Self::Diffraction(waves), Some(area)) => {
                waves.frame_in(phase, area).view(None, longest)
            }
            _ => self.frame(phase).view(area, longest),
        }
    }
}

pub(crate) struct Source<'a> {
    pub(crate) mark: &'a Mark,
    pub(crate) tool: &'a Tool,
    pub(crate) route: Route,
    pub(crate) seed: u64,
    /// In brushfuls.
    pub(crate) load: f64,
    /// Each pigment's share and the light it gives off.
    pub(crate) colors: Vec<(f64, Band)>,
}

fn color(emission: &BTreeMap<String, Color>, name: &str, library: &Library) -> Band {
    emission
        .get(name)
        .or_else(|| library.pigments.get(name).map(|p| &p.masstone))
        .map_or([0.0; 3], |color| color.linear)
}

fn mixture(
    emission: &BTreeMap<String, Color>,
    pigments: &[(String, f64)],
    library: &Library,
) -> Band {
    let total: f64 = pigments.iter().map(|(_, part)| part).sum();
    let mut mean = [0.0; 3];
    for (name, part) in pigments {
        let light = color(emission, name, library);
        for band in 0..3 {
            mean[band] += light[band] * (part / total) as f32;
        }
    }
    mean
}

impl Plasma {
    /// Mean light of a mixture, before particles spread and overlap.
    pub fn mixture(&self, pigments: &[(String, f64)], library: &Library) -> Band {
        mixture(&self.emission, pigments, library)
    }
}

impl Diffraction {
    /// Spectrum of a mixture at the aperture, before interference.
    pub fn mixture(&self, pigments: &[(String, f64)], library: &Library) -> Band {
        mixture(&self.emission, pigments, library)
    }
}

pub(crate) fn sources<'a>(
    painting: &'a Painting,
    library: &'a Library,
    emission: &BTreeMap<String, Color>,
) -> Result<Vec<Source<'a>>, PerformError> {
    let header = &painting.header;
    library.surface(header)?;
    let mut brushes = Brushes::default();
    let mut cleanings = painting.cleanings.iter().peekable();
    let mut sources = Vec::new();
    for (i, mark) in painting.marks.iter().enumerate() {
        while let Some(cleaning) = cleanings.next_if(|c| c.after <= i) {
            library.check_cleaning(cleaning)?;
            brushes.clean(cleaning);
        }
        let tool = library.tool_for(mark)?;
        let mut paint = brushes.load(mark, tool);
        // A lifted brush can still be loaded for its next mark.
        if mark.pressure.is_zero() {
            brushes.keep(mark, paint);
            continue;
        }
        let colors = paint
            .shares
            .iter()
            .map(|(name, share)| (*share, color(emission, name, library)))
            .collect();
        sources.push(Source {
            mark,
            tool,
            route: Route::new(mark, header.cell),
            seed: mix(header.seed, i as i64 + 1),
            load: paint.volume / full_load(tool),
            colors,
        });
        if mark.brush.is_some() {
            paint.volume *= left_on_tool(mark, tool, header.cell);
            brushes.keep(mark, paint);
        }
    }
    for cleaning in cleanings {
        library.check_cleaning(cleaning)?;
    }
    Ok(sources)
}
