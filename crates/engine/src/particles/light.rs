//! A long exposure in linear light. Start with thin, subpixel trails. Spread
//! some light out at several scales before compressing highlights for display.

use rayon::prelude::*;

use crate::optics::Band;
use crate::{Picture, to_bytes};

pub(super) struct Exposure {
    width: usize,
    height: usize,
    pixels: Vec<Band>,
}

impl Exposure {
    pub(super) fn new((width, height): (usize, usize)) -> Self {
        Self {
            width,
            height,
            pixels: vec![[0.0; 3]; width * height],
        }
    }

    /// A particle shares its light between the nearest four pixel centers.
    pub(super) fn point(&mut self, [x, y]: [f32; 2], color: Band, power: f32) {
        if !(-1.0..self.width as f32).contains(&x) || !(-1.0..self.height as f32).contains(&y) {
            return;
        }
        let (left, top) = (x.floor(), y.floor());
        let (fx, fy) = (x - left, y - top);
        for (row, wy) in [(top as i64, 1.0 - fy), (top as i64 + 1, fy)] {
            for (col, wx) in [(left as i64, 1.0 - fx), (left as i64 + 1, fx)] {
                if (row as usize) < self.height && (col as usize) < self.width {
                    let pixel = &mut self.pixels[row as usize * self.width + col as usize];
                    for band in 0..3 {
                        pixel[band] += color[band] * (power * wx * wy);
                    }
                }
            }
        }
    }

    pub(super) fn line(&mut self, a: [f32; 2], b: [f32; 2], color: Band, power: f32) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let length = (dx * dx + dy * dy).sqrt();
        let steps = (length.ceil() as usize).clamp(1, 1024);
        for i in 0..steps {
            let f = (i as f32 + 0.5) / steps as f32;
            self.point(
                [a[0] + f * dx, a[1] + f * dy],
                color,
                power * length / steps as f32,
            );
        }
    }

    /// Blend in progressively wider halos. On the way down, average four
    /// neighbors. On the way back up, interpolate between their centers.
    fn glow(&mut self, levels: u32) {
        if levels == 0 || self.width.min(self.height) < 2 {
            return;
        }
        let mut half = Self::new((self.width.div_ceil(2), self.height.div_ceil(2)));
        for (y, row) in self.pixels.chunks_exact(self.width).enumerate() {
            for (x, p) in row.iter().enumerate() {
                let small = &mut half.pixels[(y / 2) * half.width + x / 2];
                for band in 0..3 {
                    small[band] += 0.25 * p[band];
                }
            }
        }
        half.glow(levels - 1);
        let neighbor = |i: usize, limit: usize| {
            if i.is_multiple_of(2) {
                (i / 2).saturating_sub(1)
            } else {
                (i / 2 + 1).min(limit - 1)
            }
        };
        self.pixels
            .par_chunks_mut(self.width)
            .enumerate()
            .for_each(|(y, row)| {
                let top = (y / 2) * half.width;
                let next = neighbor(y, half.height) * half.width;
                for (x, p) in row.iter_mut().enumerate() {
                    let (left, right) = (x / 2, neighbor(x, half.width));
                    for (band, v) in p.iter_mut().enumerate() {
                        let blur = |i: usize| {
                            0.75 * half.pixels[i + left][band] + 0.25 * half.pixels[i + right][band]
                        };
                        *v += 0.83 * (0.75 * blur(top) + 0.25 * blur(next));
                    }
                }
            });
    }

    pub(super) fn finish(mut self, background: Band, exposure: f32) -> Picture {
        self.glow(6);
        let mut rgba = vec![255; 4 * self.pixels.len()];
        rgba.par_chunks_mut(4)
            .zip(&self.pixels)
            .for_each(|(pixel, light)| {
                // Only the hottest cores wash out to white.
                let peak = light.iter().copied().fold(0.0, f32::max) * exposure;
                let white = (peak - 2.0).max(0.0) * 0.07;
                let mapped = std::array::from_fn(|band| {
                    let energy = light[band] * exposure + white;
                    background[band] + energy / (1.0 + energy)
                });
                pixel[..3].copy_from_slice(&to_bytes(mapped));
            });
        Picture {
            width: self.width as u32,
            height: self.height as u32,
            rgba,
        }
    }
}
