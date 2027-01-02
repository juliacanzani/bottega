//! Plasma performs the score as a steady stream of moving lights. Every mark
//! drives the flow, including a clean brush. Only a charged brush emits light.
//! Trace each flight once, then move a short exposure along it to make a loop.

mod field;
mod light;

use std::f64::consts::TAU;

use bottega_score::Painting;
use kurbo::Vec2;
use rayon::prelude::*;

use crate::animation::{Source, sources};
use crate::noise::{mix, smooth, unit};
use crate::optics::Band;
use crate::{Library, Model, PerformError, Picture, grid, track_width};
use field::Field;
use light::Exposure;

/// Keep a dense score within about 60 MB of trajectories.
const MAX_PARTICLES: usize = 140_000;
/// Particles per meter from a full brush.
const DENSITY: f64 = 43_000.0;
const STEPS: usize = 48;

/// The flights in one score. A frame can be taken at any phase, in any order.
pub struct Particles {
    size: (usize, usize),
    background: Band,
    exposure: f32,
    flights: Vec<Flight>,
}

struct Flight {
    /// Positions in cells, at equal intervals of time.
    track: [[f32; 2]; STEPS + 1],
    phase: f32,
    light: Band,
    tail: f32,
    spark: f32,
}

impl Particles {
    /// Build a common field from the paths themselves, without an oil canvas.
    pub fn perform(painting: &Painting, library: &Library) -> Result<Self, PerformError> {
        let header = &painting.header;
        let Model::Plasma(plasma) = &library.medium(header)?.model else {
            return Err(PerformError::WrongModel(header.medium.clone(), "particles"));
        };
        let size = grid(header)?;
        let sources = sources(painting, library, &plasma.emission)?;

        // Distribute a fixed upper budget proportionally, even when there
        // are thousands of strokes. A dab emits from a ring around its center.
        let mut total = 0.0;
        let ends: Vec<f64> = sources
            .iter()
            .map(|s| {
                let extent = s.route.length.max(2.0 * s.tool.width);
                total += (extent * DENSITY * s.load.min(4.0).sqrt()).min(MAX_PARTICLES as f64);
                total
            })
            .collect();
        let count = (total.ceil() as usize).min(MAX_PARTICLES);
        let mut flights = Vec::new();
        if count > 0 {
            let field = Field::new(header, &sources, plasma.turbulence);
            flights = (0..count)
                .into_par_iter()
                .map(|i| {
                    let at = (i as f64 + 0.5) * total / count as f64;
                    let index = ends.partition_point(|&end| end <= at);
                    let source = &sources[index];
                    let start = index.checked_sub(1).map_or(0.0, |j| ends[j]);
                    let number = ((at - start) * count as f64 / total) as i64;
                    source.trace(&field, plasma.travel, header.cell, mix(source.seed, number))
                })
                .collect();
        }
        Ok(Self {
            size,
            background: plasma.background.linear,
            exposure: plasma.exposure,
            flights,
        })
    }

    /// Phase runs from 0 to 1 over one complete cycle. Each particle fades out
    /// before it returns to its source, including at the seam of the loop.
    pub fn frame(&self, phase: f64) -> Picture {
        let mut image = Exposure::new(self.size);
        let phase = phase.rem_euclid(1.0) as f32;
        for flight in &self.flights {
            let age = (flight.phase + phase).fract();
            let fade = (age * 12.0).min(1.0) * ((1.0 - age) * 4.0).min(1.0);
            let color = flight.light.map(|v| v * fade);
            let head = age * STEPS as f32;
            let tip = flight.at(head);
            image.point(tip, color, flight.spark);
            let mut end = head;
            let mut to = tip;
            let tail = (head - flight.tail).max(0.0);
            while end > tail {
                let start = (end.ceil() - 1.0).max(tail);
                let from = flight.at(start);
                let power = 1.0 - (head - 0.5 * (start + end)) / flight.tail;
                image.line(from, to, color, power);
                to = from;
                end = start;
            }
        }
        image.finish(self.background, self.exposure)
    }
}

impl Source<'_> {
    fn trace(&self, field: &Field, travel: f64, cell: f64, seed: u64) -> Flight {
        let sample = |i| unit(seed, i);
        let dab = self.route.length == 0.0;
        let t = if dab { 0.0 } else { sample(1) };
        let distance = t * self.route.length;
        let (mut p, mut direction) = self.route.at(distance);
        let pressure = self.mark.pressure.at(t);
        let width = track_width(self.tool, pressure);
        let spark = sample(2).powi(14);

        // Some particles follow narrow, wandering strands, others escape as
        // individual sparks. Neighbors on a strand get the same initial kick.
        let strand = (sample(3) * 7.0).floor();
        let wave = smooth(self.seed, distance / 0.033, strand) - 0.5;
        let across = wave + (sample(4) - 0.5) * (0.035 + sample(5).powi(4));
        let mut velocity = if dab {
            direction = Vec2::from_angle(TAU * sample(6));
            p += direction * (width * (0.04 + 0.36 * sample(7)));
            direction + direction.turn_90() * 0.45
        } else {
            p += direction.turn_90() * (width * across);
            direction * 0.75 + direction.turn_90() * (2.4 * across)
        };
        velocity += Vec2::from_angle(TAU * sample(8)) * (0.06 + spark);
        // A fine brush keeps its particles close to the path. A wide one
        // spreads its charge over more space, leaving room for detail.
        let reach = (self.tool.width / 0.012).sqrt().min(1.0);
        let step = travel * reach * (0.5 + 0.8 * sample(9)) * (0.3 + pressure) / STEPS as f64;
        let drag = 0.08 + 0.22 * sample(10);
        let mut track = [[0.0; 2]; STEPS + 1];
        for point in &mut track {
            *point = [(p.x / cell) as f32 - 0.5, (p.y / cell) as f32 - 0.5];
            velocity = velocity.lerp(field.velocity(p), drag);
            p += velocity * step;
        }
        let mut choice = sample(11);
        let mut color = [0.0; 3];
        for &(share, light) in &self.colors {
            color = light;
            choice -= share;
            if choice <= 0.0 {
                break;
            }
        }
        // A wave of brighter particles travels along each source. Particles
        // born together carry that energy with them as they drift away.
        let age = sample(13);
        let along = if dab {
            sample(6)
        } else {
            distance / (1.35 * travel)
        };
        let wave = 0.5 + 0.5 * (TAU * (age + along + unit(self.seed, 23))).cos();
        let pulse = 0.35 + 2.4 * wave.powi(4);
        let energy = pressure
            * self.load.min(4.0).sqrt()
            * pulse
            * (0.055 + 0.85 * sample(12).powi(7))
            * (0.012 / self.tool.width).min(1.0);
        Flight {
            track,
            // One minute between marks offsets their streams by a quarter turn.
            phase: (age - self.mark.start / 240.0).rem_euclid(1.0) as f32,
            light: color.map(|v| v * energy as f32),
            tail: (1.0 + 8.0 * sample(14).powi(2) + 7.0 * spark) as f32,
            spark: (1.0 + 110.0 * spark) as f32,
        }
    }
}

impl Flight {
    fn at(&self, time: f32) -> [f32; 2] {
        let i = time as usize;
        let (a, b) = (self.track[i], self.track[i + 1]);
        std::array::from_fn(|axis| a[axis] + time.fract() * (b[axis] - a[axis]))
    }
}
