//! Write the score into a transmitting screen. Emitters add as complex
//! amplitudes. A clean, empty brush introduces a local phase delay.

use std::f64::consts::{PI, TAU};

use kurbo::{Point, Vec2};

use super::{Complex, Grid, Spectrum};
use crate::animation::Source;
use crate::noise::unit;
use crate::{Diffraction, track_width};

/// True if there is any light to propagate.
pub(super) fn illuminate(
    aperture: &mut [Spectrum],
    grid: &Grid,
    sources: &[Source],
    medium: &Diffraction,
    seed: u64,
) -> bool {
    // The seed sets the angle of the incoming light. All paths see the
    // same illumination so identical paths can cancel one another.
    let tilt = Vec2::from_angle(TAU * unit(seed, 0)) * 0.18;
    let origin = unit(seed, 1);
    let mut lit = false;
    let mut plate = Plate::default();
    for source in sources {
        let length = source.route.length;
        let dab = length == 0.0;
        let count = ((length / (grid.pitch * 0.75)).ceil() as usize).clamp(1, 262144);
        let ds = length / count as f64;
        let delay = origin + (source.mark.start / 240.0).fract();
        let amplitude: [f64; 3] = std::array::from_fn(|band| {
            let color: f64 = source
                .colors
                .iter()
                .map(|(part, color)| part * f64::from(color[band]))
                .sum();
            (color * source.load.min(4.0)).sqrt()
        });
        if source.load > 0.0 && amplitude == [0.0; 3] {
            continue;
        }
        for i in 0..count {
            let t = if dab {
                0.0
            } else {
                (i as f64 + 0.5) / count as f64
            };
            let pressure = source.mark.pressure.at(t);
            if pressure == 0.0 {
                continue;
            }
            let (point, direction) = source.route.at(length * t);
            let width = track_width(source.tool, pressure);
            if source.load == 0.0 {
                if lit {
                    plate.touch(grid, point, width, pressure);
                }
                continue;
            }
            let strength = pressure * (source.tool.width / 0.012).sqrt().clamp(0.4, 1.5);
            let mut expose = |p: Point| {
                let wave = std::array::from_fn(|band| {
                    let wavelength = medium.wavelengths[band];
                    let phase = TAU * (delay + p.to_vec2().dot(tilt) / wavelength);
                    // Integrate along a slit. A single point acts as one
                    // pinhole and stays visible at any sampling resolution.
                    let weight = if dab {
                        1.6
                    } else {
                        0.5 * ds / (wavelength * medium.distance).sqrt()
                    };
                    Complex::from_polar((weight * strength * amplitude[band]) as f32, phase as f32)
                });
                deposit(aperture, grid, p, wave)
            };
            lit |= if dab {
                expose(point)
            } else {
                let edge = direction.turn_90() * (0.5 * width);
                let left = expose(point - edge);
                let right = expose(point + edge);
                left || right
            };
        }
        plate.apply(aperture);
    }
    lit
}

impl Grid {
    fn at(&self, p: Point) -> Vec2 {
        p.to_vec2() / self.pitch + Vec2::splat(self.pad as f64)
    }
}

/// Share each line sample between four neighbors to preserve its strength
/// and position as the path turns.
fn deposit(aperture: &mut [Spectrum], grid: &Grid, p: Point, wave: Spectrum) -> bool {
    let at = grid.at(p);
    if !(0.0..(grid.cols - 1) as f64).contains(&at.x)
        || !(0.0..(grid.rows - 1) as f64).contains(&at.y)
    {
        return false;
    }
    let i = at.y as usize * grid.cols + at.x as usize;
    let (u, v) = (at.x.fract() as f32, at.y.fract() as f32);
    for (row, weight) in [(i, 1.0 - v), (i + grid.cols, v)] {
        for (j, scale) in [(row, weight * (1.0 - u)), (row + 1, weight * u)] {
            for band in 0..3 {
                aperture[j][band] += wave[band] * scale;
            }
        }
    }
    true
}

/// Keep the strongest contact in a stroke. A single pass can give the
/// light up to half a turn of delay, however often the path is sampled.
#[derive(Default)]
struct Plate {
    mask: Vec<f32>,
    touched: Vec<usize>,
}

impl Plate {
    fn touch(&mut self, grid: &Grid, p: Point, width: f64, pressure: f64) {
        if self.mask.is_empty() {
            self.mask.resize(grid.cols * grid.rows, 0.0);
        }
        let center = grid.at(p);
        let radius = (0.5 * width / grid.pitch).max(1.0);
        let span =
            |at: f64, end| (at - radius).ceil() as usize..((at + radius + 1.0) as usize).min(end);
        for y in span(center.y, grid.rows) {
            for x in span(center.x, grid.cols) {
                let d = Vec2::new(x as f64, y as f64) - center;
                let weight = ((1.0 - d.hypot2() / (radius * radius)) * 3.0).clamp(0.0, 1.0);
                if weight > 0.0 {
                    let i = y * grid.cols + x;
                    if self.mask[i] == 0.0 {
                        self.touched.push(i);
                    }
                    self.mask[i] = self.mask[i].max((weight * pressure) as f32);
                }
            }
        }
    }

    fn apply(&mut self, aperture: &mut [Spectrum]) {
        for i in self.touched.drain(..) {
            let delay = Complex::from_polar(1.0, PI as f32 * self.mask[i]);
            for wave in &mut aperture[i] {
                *wave *= delay;
            }
            self.mask[i] = 0.0;
        }
    }
}
