//! Ink floated on a viscous bath and transferred to paper. A sample follows
//! the bath backward to the drop it came from. No intermediate raster is
//! resampled, so a thin line can stretch and fold without diffusing away.

mod flow;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::f64::consts::PI;

use bottega_score::{Cleaning, Header, Mark};
use kurbo::Vec2;
use rayon::prelude::*;

use crate::config::Color;
use crate::noise::{mix, smooth, unit};
use crate::optics::Band;
use crate::perform::{Route, brush_for, check_cleaning, empty, find};
use crate::{Brushes, Library, Light, Model, PerformError, Picture, Tool, grid, to_bytes};
use flow::{Comb, Drop, Stylus};

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Marbling {
    /// Reflectance of the bare print stock.
    pub paper: Color,
    /// Effective film thickness after spreading, in meters.
    pub film: f64,
    /// Kinematic viscosity of the bath, in square meters per second.
    pub viscosity: f64,
    /// Tool speed in meters per second.
    pub speed: f64,
    /// Center spacing and effective sizes of the two sets of teeth, in meters.
    pub comb_pitch: f64,
    pub rake_pitch: f64,
    pub comb_tine: f64,
    pub rake_tine: f64,
    /// Transverse width of the wetted contact, in meters.
    pub comb_width: f64,
    pub rake_width: f64,
    /// Ink reflectance on paper. Unlisted pigments use their masstone.
    pub inks: BTreeMap<String, Color>,
}

/// A bath in score order. Only the changes to the floating film are kept,
/// so a print can be taken at any point without disturbing the next pass.
#[derive(Clone)]
pub struct Bath<'a> {
    library: &'a Library,
    config: &'a Marbling,
    header: Header,
    size: (usize, usize),
    brushes: Brushes,
    marks: i64,
    passes: Vec<Pass>,
}

struct Source<'a> {
    mark: &'a Mark,
    tool: &'a Tool,
    route: Route,
    seed: u64,
}

impl<'a> Bath<'a> {
    pub fn new(header: &Header, library: &'a Library) -> Result<Self, PerformError> {
        find(&library.surfaces, "surface", &header.support)?;
        let Model::Marbling(config) = &find(&library.media, "medium", &header.medium)?.model else {
            return Err(PerformError::WrongModel(
                header.medium.clone(),
                "a marbling bath",
            ));
        };
        Ok(Self {
            library,
            config,
            header: header.clone(),
            size: grid(header)?,
            brushes: Brushes::default(),
            marks: 0,
            passes: Vec::new(),
        })
    }

    pub fn add(&mut self, mark: &Mark) -> Result<(), PerformError> {
        let tool = brush_for(self.library, mark)?;
        let mut paint = self.brushes.load(mark, tool);
        self.marks += 1;
        // A lifted brush can still be loaded for its next mark.
        if !mark.pressure.is_zero() {
            let s = Source {
                mark,
                tool,
                route: Route::new(mark, self.header.cell),
                seed: mix(self.header.seed, self.marks),
            };
            if paint.volume > 0.0 {
                let (drops, left) = self.config.drops(&s, paint.volume, self.header.cell);
                paint.volume *= left;
                if !drops.is_empty() {
                    let deposit = Deposit::new(self.config, &paint.shares, self.library);
                    self.passes.push(Pass::Scatter(drops, deposit));
                }
            } else if let Some(comb) = Comb::pass(self.config, &s, &self.header) {
                self.passes.push(Pass::Rake(comb));
                return Ok(());
            }
            if s.route.length > 0.0 && !self.passes.is_empty() {
                self.passes
                    .push(Pass::Draw(Stylus::new(self.config, &s, self.header.cell)));
            }
        }
        self.brushes.keep(mark, paint);
        Ok(())
    }

    pub fn clean(&mut self, cleaning: &Cleaning) -> Result<(), PerformError> {
        check_cleaning(self.library, cleaning)?;
        self.brushes.clean(cleaning);
        Ok(())
    }

    pub fn brushes(&self) -> &Brushes {
        &self.brushes
    }

    pub fn config(&self) -> &Marbling {
        self.config
    }

    pub fn render(&self, light: &Light) -> Picture {
        self.config
            .render(&self.passes, &self.header, self.size, light)
    }
}

/// Normalized pigment profile in the original, undisturbed drop. The
/// carrier can spread farther than the pigment. Integrating density over
/// the disk gives the same pigment mass for any value of the shape factor.
#[derive(Clone)]
struct Deposit {
    color: Band,
    shape: f64,
    peak: f64,
}

impl Deposit {
    fn new(config: &Marbling, shares: &[(String, f64)], library: &Library) -> Self {
        let liquid = shares
            .iter()
            .filter(|(name, _)| library.pigments[name].is_liquid())
            .map(|(_, share)| share)
            .sum::<f64>();
        let shape = 0.2 + 8.0 * liquid;
        Self {
            color: config.mixture(shares, library),
            shape,
            peak: shape / -(-shape).exp_m1(),
        }
    }

    fn print(&self, paper: Band, fraction: f64) -> Band {
        let density = (self.peak * (-self.shape * fraction).exp()) as f32;
        std::array::from_fn(|i| {
            // Optical density is proportional to the pigment thickness.
            let white = paper[i].max(self.color[i]);
            white * (self.color[i] / white).powf(density)
        })
    }
}

#[derive(Clone)]
enum Pass {
    Scatter(Vec<Drop>, Deposit),
    Draw(Stylus),
    Rake(Comb),
}

impl Marbling {
    /// Mix optical density within a brush. Separate drops retain their identity.
    pub fn mixture(&self, pigments: &[(String, f64)], library: &Library) -> Band {
        let mut total = 0.0;
        let mut log = [0.0; 3];
        for (name, part) in pigments {
            let Some(pigment) = library.pigments.get(name) else {
                continue;
            };
            total += part;
            let color = self.inks.get(name).unwrap_or(&pigment.masstone);
            for (sum, band) in log.iter_mut().zip(color.linear) {
                *sum += part * f64::from(band.max(1e-6)).ln();
            }
        }
        if total == 0.0 {
            return [0.0; 3];
        }
        log.map(|sum| (sum / total).exp() as f32)
    }

    pub(crate) fn validate(&self) -> Result<(), &'static str> {
        for (name, value) in [
            ("film", self.film),
            ("viscosity", self.viscosity),
            ("speed", self.speed),
            ("comb_pitch", self.comb_pitch),
            ("rake_pitch", self.rake_pitch),
            ("comb_tine", self.comb_tine),
            ("rake_tine", self.rake_tine),
        ] {
            if !value.is_finite() || value <= 0.0 {
                return Err(name);
            }
        }
        for (name, width, pitch) in [
            ("comb_width", self.comb_width, self.comb_pitch),
            ("rake_width", self.rake_width, self.rake_pitch),
        ] {
            if !(width > 0.0 && width < pitch) {
                return Err(name);
            }
        }
        Ok(())
    }

    fn reach(&self, size: f64) -> f64 {
        size * size * self.speed / self.viscosity
    }

    /// Gather the same volumes that leave the numbered brush into successive
    /// drops, one per tap. A stationary dab always falls at its exact point.
    fn drops(&self, s: &Source, volume: f64, cell: f64) -> (Vec<Drop>, f64) {
        let spacing = 1.4 * s.tool.width;
        let mut taps: Vec<(f64, f64)> = Vec::new();
        let mut next = 0.0;
        let left = empty(s.mark, s.tool, &s.route, cell, |touch, share| {
            if share <= 0.0 {
                return;
            }
            if touch.traveled >= next {
                let interval = 0.4 + 1.2 * unit(s.seed, taps.len() as i64);
                next = touch.traveled + spacing * interval;
                taps.push((0.0, 0.0));
            }
            let (at, amount) = taps.last_mut().unwrap();
            *at += touch.traveled * share;
            *amount += share;
        });
        let drops = taps
            .into_iter()
            .enumerate()
            .map(|(i, (at, amount))| {
                let (point, tangent) = s.route.at(at / amount);
                let scatter = if s.route.length == 0.0 {
                    0.0
                } else {
                    (unit(!s.seed, i as i64) - 0.5) * s.tool.width.min(s.route.length)
                };
                Drop {
                    center: point.to_vec2() + Vec2::new(-tangent.y, tangent.x) * scatter,
                    radius_sq: amount * volume / (PI * self.film),
                }
            })
            .collect();
        (drops, left)
    }

    fn trace(&self, passes: &[Pass], mut p: Vec2) -> Band {
        for pass in passes.iter().rev() {
            match pass {
                Pass::Scatter(drops, deposit) => {
                    for drop in drops.iter().rev() {
                        let Some(before) = drop.before(p) else {
                            let d = p - drop.center;
                            return deposit.print(self.paper.linear, d.dot(d) / drop.radius_sq);
                        };
                        p = before;
                    }
                }
                Pass::Rake(comb) => p = comb.before(p),
                Pass::Draw(stylus) => p = stylus.before(p),
            }
        }
        self.paper.linear
    }

    fn render(
        &self,
        passes: &[Pass],
        header: &Header,
        (width, height): (usize, usize),
        light: &Light,
    ) -> Picture {
        let mut rgba = vec![255; width * height * 4];
        let paper = Paper::new(header, light);
        let cell = header.cell;
        // Share corners between adjacent pixels. Only sample the interior
        // again where a thin strand crosses the pixel. Bounded strips avoid
        // keeping a second, floating-point image of the whole sheet.
        const ROWS: usize = 32;
        let sample = |x: f64, y: f64| {
            let p = Vec2::new(x, y) * cell;
            self.trace(passes, p + paper.grain(p) * 0.00012)
        };
        rgba.par_chunks_mut((4 * width * ROWS).max(4))
            .enumerate()
            .for_each(|(strip, pixels)| {
                let y0 = strip * ROWS;
                let mut top: Vec<_> = (0..=width).map(|x| sample(x as f64, y0 as f64)).collect();
                let mut bottom = vec![[0.0; 3]; width + 1];
                for (row, line) in pixels.chunks_exact_mut(4 * width).enumerate() {
                    let y = (y0 + row) as f64;
                    for (x, color) in bottom.iter_mut().enumerate() {
                        *color = sample(x as f64, y + 1.0);
                    }
                    for (x, pixel) in line.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                        let corners = [top[x], top[x + 1], bottom[x], bottom[x + 1]];
                        let x = x as f64;
                        let center = Vec2::new(x + 0.5, y + 0.5) * cell;
                        let ink = coverage(corners, |dx, dy| sample(x + dx, y + dy));
                        let printed = paper.transfer(center, ink, self.paper.linear);
                        pixel[..3].copy_from_slice(&to_bytes(printed));
                    }
                    std::mem::swap(&mut top, &mut bottom);
                }
            });
        Picture {
            width: width as u32,
            height: height as u32,
            rgba,
        }
    }
}

/// Integrate overlapping strands as reflectance only when taking the print.
/// The floating film never blends neighboring drops into a third pigment.
fn coverage(corners: [Band; 4], sample: impl Fn(f64, f64) -> Band) -> Band {
    let [a, b, c, d] = corners;
    let mean: Band = std::array::from_fn(|i| 0.25 * (a[i] + b[i] + c[i] + d[i]));
    if corners
        .iter()
        .all(|v| (0..3).all(|i| (v[i] - mean[i]).abs() < 0.018))
    {
        return mean;
    }
    // A rotated grid gives four different positions on each axis.
    let a = sample(0.125, 0.625);
    let b = sample(0.375, 0.125);
    let c = sample(0.625, 0.875);
    let d = sample(0.875, 0.375);
    std::array::from_fn(|i| 0.2 * (mean[i] + a[i] + b[i] + c[i] + d[i]))
}

struct Paper {
    seed: u64,
    slope: Vec2,
    center: Vec2,
    parallax: f64,
    exposure: f32,
}

impl Paper {
    fn new(header: &Header, light: &Light) -> Self {
        let (s, c) = light.azimuth.to_radians().sin_cos();
        let rake = (1.0 - light.ambient) / light.elevation.to_radians().tan().max(0.2);
        // For a near lamp, the horizontal light direction also depends
        // on where the fiber sits relative to the center of the sheet.
        let height = f64::from(light.distance * light.elevation.to_radians().sin())
            * header.width.max(header.height);
        Self {
            seed: header.seed,
            slope: Vec2::new(s as f64, -c as f64) * rake as f64,
            center: Vec2::new(header.width, header.height) * 0.5,
            parallax: if height > 0.0 {
                f64::from(1.0 - light.ambient) / height
            } else {
                0.0
            },
            exposure: light.exposure,
        }
    }

    /// Microscopic texture stays on the paper as the ink is stretched.
    fn grain(&self, p: Vec2) -> Vec2 {
        let x = p.x * 1000.0;
        let y = p.y * 1000.0;
        let fiber = smooth(self.seed, 2.1 * x + 0.6 * y, 8.0 * y - 0.2 * x) - 0.5;
        let speck = smooth(!self.seed, 9.7 * x, 9.7 * y) - 0.5;
        Vec2::new(fiber, speck)
    }

    fn transfer(&self, p: Vec2, ink: Band, paper: Band) -> Band {
        let g = self.grain(p);
        // Some fibers take little pigment, exposing part of the sheet.
        let pores = smooth(self.seed, p.x * 1300.0, p.y * 1100.0) - 0.5;
        let bare = 0.55 * (g.x + g.y + 0.5 * pores - 0.28).max(0.0).powi(2) as f32;
        let slope = self.slope - (p - self.center) * self.parallax;
        let light =
            (1.0 + 0.18 * (g.x + g.y) + 0.13 * slope.dot(g) + 0.10 * pores) as f32 * self.exposure;
        std::array::from_fn(|i| light * (ink[i] + bare * (paper[i] - ink[i])))
    }
}
