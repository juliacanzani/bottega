//! Diffraction treats a score as a luminous aperture. The edges of each
//! loaded stroke are coherent slits. Their waves can reinforce or cancel
//! before any light is mapped to a display color.

mod aperture;
mod propagate;

use std::f64::consts::TAU;

use bottega_score::Painting;
use rayon::prelude::*;
use rustfft::num_complex::Complex32 as Complex;

use crate::animation::sources;
use crate::optics::Band;
use crate::{Area, Diffraction, Library, Model, PerformError, Picture, grid, to_bytes};

type Spectrum = [Complex; 3];

/// The field of complex amplitudes on the screen. A new phase needs only
/// a rotation of each band. No new paths or transforms are needed.
pub struct Waves {
    size: (usize, usize),
    stride: usize,
    step: f64,
    screen: Vec<Spectrum>,
    background: Band,
    exposure: f32,
}

struct Grid {
    cols: usize,
    rows: usize,
    pad: usize,
    /// Spacing of samples on the aperture and screen, in meters.
    pitch: f64,
}

impl Grid {
    fn new((w, h): (usize, usize), cell: f64, medium: &Diffraction) -> Self {
        // Twelve samples per shortest wavelength. Bound the working set,
        // independent of the resolution of the final image.
        let shortest = medium.wavelengths.into_iter().fold(f64::INFINITY, f64::min);
        let extent = w.max(h) as f64 * cell + 2.0 * medium.reach;
        let pitch = (shortest / 12.0).max(extent / 1792.0);
        // Padding has two jobs. Nearby off-screen sources can contribute,
        // but waves cannot wrap around to the opposite edge.
        let pad = (medium.reach / pitch).ceil() as usize + 1;
        let side = |cells: usize| {
            let length = (cells as f64 * cell / pitch).ceil() as usize + 2 * pad + 2;
            // Sizes with small prime factors keep the FFT fast.
            (length..)
                .find(|&n| {
                    let mut rest = n;
                    for factor in [2, 3, 5] {
                        while rest.is_multiple_of(factor) {
                            rest /= factor;
                        }
                    }
                    rest == 1
                })
                .unwrap()
        };
        Self {
            cols: side(w),
            rows: side(h),
            pad,
            pitch,
        }
    }
}

impl Waves {
    pub fn perform(painting: &Painting, library: &Library) -> Result<Self, PerformError> {
        let header = &painting.header;
        let Model::Diffraction(medium) = &library.medium(header)?.model else {
            return Err(PerformError::WrongModel(
                header.medium.clone(),
                "diffraction",
            ));
        };
        let size = grid(header)?;
        let sources = sources(painting, library, &medium.emission)?;
        let grid = Grid::new(size, header.cell, medium);
        let step = header.cell / grid.pitch;
        let stride = (size.0 as f64 * step).ceil() as usize + 2;
        let rows = (size.1 as f64 * step).ceil() as usize + 2;
        let mut screen = vec![[Complex::ZERO; 3]; grid.cols * grid.rows];
        if aperture::illuminate(&mut screen, &grid, &sources, medium, header.seed) {
            propagate::propagate(&mut screen, &grid, medium);
        }
        // Discard the guard bands once the waves have arrived.
        for j in 0..rows {
            let start = (grid.pad + j) * grid.cols + grid.pad;
            screen.copy_within(start..start + stride, j * stride);
        }
        screen.truncate(stride * rows);
        screen.shrink_to_fit();
        // Meter the actual field once, after interference. In particular a
        // canceled pair of strokes should not dim any other lights.
        let power: f64 = screen
            .iter()
            .flatten()
            .map(|wave| f64::from(wave.norm_sqr()))
            .sum();
        let mean = (power / screen.len() as f64) as f32;
        Ok(Self {
            size,
            stride,
            step,
            screen,
            background: medium.background.linear,
            // Reserve headroom for densely written scores.
            exposure: medium.exposure / (3.0 * mean).hypot(1.0),
        })
    }

    /// A phase-sensitive view. Keep some time-averaged intensity, then
    /// light the passing crests more strongly to reveal the wave motion.
    pub fn frame(&self, phase: f64) -> Picture {
        self.frame_in(
            phase,
            Area {
                left: 0,
                top: 0,
                width: self.size.0 as u32,
                height: self.size.1 as u32,
            },
        )
    }

    /// Keep the full field and exposure, but only sample the requested pixels.
    pub(crate) fn frame_in(&self, phase: f64, area: Area) -> Picture {
        let (width, height) = (area.width as usize, area.height as usize);
        let phase = phase.rem_euclid(1.0);
        let angle = TAU * phase;
        // Three passing crests in four seconds. A small periodic phase
        // offset lets the colors drift apart and meet again at the seam.
        let slip = 0.56 * angle.sin();
        let rotor =
            [-slip, 0.0, slip].map(|shift| Complex::from_polar(1.0, (3.0 * angle + shift) as f32));
        let sample = |i: usize| {
            let t = (i as f64 + 0.5) * self.step;
            (t as usize, t.fract() as f32)
        };
        let xs: Vec<_> = (0..width).map(|i| sample(i + area.left as usize)).collect();
        let mut rgba = vec![255; width * height * 4];
        rgba.par_chunks_exact_mut(width * 4)
            .enumerate()
            .for_each(|(y, row)| {
                let (j, b) = sample(y + area.top as usize);
                let top = &self.screen[j * self.stride..];
                let bottom = &top[self.stride..];
                for (pixel, &(i, a)) in row.as_chunks_mut::<4>().0.iter_mut().zip(&xs) {
                    // Interpolate amplitudes before taking intensity so an
                    // opposite pair stays dark even between screen samples.
                    let power = std::array::from_fn(|band| {
                        let across =
                            |row: &[Spectrum]| row[i][band] * (1.0 - a) + row[i + 1][band] * a;
                        let wave = across(top) * (1.0 - b) + across(bottom) * b;
                        let crest = wave.re * rotor[band].re + wave.im * rotor[band].im;
                        let intensity = wave.norm_sqr();
                        // A broad skirt and a narrow core on the positive crest.
                        let front = crest.max(0.0).powi(2) / (intensity + 1e-15);
                        self.exposure
                            * intensity
                            * (0.047 + 0.21 * front.powi(2) + 3.4 * front.powi(12))
                    });
                    let peak = power.into_iter().fold(0.0, f32::max);
                    let white = (peak - 3.4).max(0.0) * 0.047;
                    let light = sensor(power).map(|v| {
                        let v = v + white;
                        let t = v / (1.0 + v);
                        t * (0.19 + 0.81 * t)
                    });
                    let light = std::array::from_fn(|band| {
                        let floor = self.background[band];
                        floor + (1.0 - floor) * light[band]
                    });
                    pixel[..3].copy_from_slice(&to_bytes(light));
                }
            });
        Picture {
            width: area.width,
            height: area.height,
            rgba,
        }
    }
}

/// Overlapping response curves keep individual fringes luminous.
fn sensor([r, g, b]: Band) -> Band {
    [
        1.15 * r + 0.016 * g + 0.075 * b,
        0.12 * r + 0.95 * g + 0.049 * b,
        0.02 * r + 0.66 * g + 1.18 * b,
    ]
}
