//! The score drives one current shared by all the particles. Build it on a
//! coarser grid than the picture, then sample between the grid points.

use bottega_score::Header;
use kurbo::{Point, Vec2};
use rayon::prelude::*;

use super::Source;
use crate::noise::{mix, smooth};
use crate::track_width;

/// Room for strokes and particles to enter from outside the picture.
const BORDER: usize = 32;

pub(super) struct Field {
    pitch: f64,
    columns: usize,
    rows: usize,
    flow: Vec<Vec2>,
}

impl Field {
    pub(super) fn new(header: &Header, sources: &[Source], turbulence: f64) -> Self {
        let pitch = (header.width.max(header.height) / 512.0).max(0.0005);
        let [columns, rows] = [header.width, header.height]
            .map(|side| (side / pitch).ceil() as usize + 2 * BORDER + 1);
        let mut field = Self {
            pitch,
            columns,
            rows,
            flow: vec![Vec2::ZERO; columns * rows],
        };
        for source in sources {
            field.stroke(source);
        }

        // Turn the slope of smooth noise through a right angle. The resulting
        // current runs around hills and valleys instead of collecting in them.
        field
            .flow
            .par_chunks_mut(columns)
            .enumerate()
            .for_each(|(y, row)| {
                for (x, flow) in row.iter_mut().enumerate() {
                    let curl = |scale: f64, octave| {
                        let seed = mix(header.seed, octave);
                        let x = (x as f64 - BORDER as f64) * pitch / scale;
                        let y = (y as f64 - BORDER as f64) * pitch / scale;
                        let n = |dx, dy| smooth(seed, x + dx, y + dy);
                        Vec2::new(n(0.0, 0.1) - n(0.0, -0.1), n(-0.1, 0.0) - n(0.1, 0.0)) * 5.0
                    };
                    let eddies = curl(0.031, 1) + curl(0.013, 2) * 0.52 + curl(0.005, 3) * 0.18;
                    // Many strokes in the same direction should reinforce one
                    // another without sending particles arbitrarily fast.
                    *flow = *flow / (0.7 + flow.hypot()) + eddies * turbulence;
                }
            });
        field
    }

    fn at(&self, p: Point) -> Vec2 {
        p.to_vec2() / self.pitch + Vec2::splat(BORDER as f64)
    }

    /// Deposit the tangent with a soft falloff. A dab turns in place. An
    /// empty brush combs the current more strongly than a loaded one.
    fn stroke(&mut self, source: &Source) {
        let length = source.route.length;
        let step = self.pitch.max(source.tool.width * 0.18);
        let steps = ((length / step).ceil() as usize).clamp(1, 65536);
        for i in 0..steps {
            let t = if length == 0.0 {
                0.0
            } else {
                (i as f64 + 0.5) / steps as f64
            };
            let pressure = source.mark.pressure.at(t);
            if pressure == 0.0 {
                continue;
            }
            let (p, direction) = source.route.at(t * length);
            let at = self.at(p);
            let width = track_width(source.tool, pressure) / self.pitch;
            let radius = (width * if length == 0.0 { 2.0 } else { 0.85 }).max(2.0);
            let extent = |center: f64, limit| {
                (center - radius).ceil() as usize..((center + radius + 1.0) as usize).min(limit)
            };
            for y in extent(at.y, self.rows) {
                for x in extent(at.x, self.columns) {
                    let delta = (Vec2::new(x as f64, y as f64) - at) / radius;
                    let falloff = (1.0 - delta.hypot2()).max(0.0);
                    let velocity = if length == 0.0 {
                        Vec2::new(-delta.y, delta.x) * 12.0
                    } else {
                        direction * (step / (radius * self.pitch))
                    };
                    let force = if source.load > 0.0 { 1.0 } else { 4.0 };
                    self.flow[y * self.columns + x] +=
                        velocity * (force * pressure * falloff * falloff);
                }
            }
        }
    }

    pub(super) fn velocity(&self, p: Point) -> Vec2 {
        let at = self.at(p);
        let x = at.x.clamp(0.0, (self.columns - 1) as f64);
        let y = at.y.clamp(0.0, (self.rows - 1) as f64);
        let col = (x as usize).min(self.columns - 2);
        let row = (y as usize).min(self.rows - 2);
        let i = row * self.columns + col;
        let across = |i: usize| self.flow[i].lerp(self.flow[i + 1], x - col as f64);
        across(i).lerp(across(i + self.columns), y - row as f64)
    }
}
