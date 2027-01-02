//! Backward maps on a floating film. All coordinates and lengths are meters.
//! See research/paper-marbling.md for the derivations and assumptions.

use bottega_score::Header;
use kurbo::Vec2;

use super::{Marbling, Source};
use crate::{Shape, track_width};

#[derive(Clone)]
pub(super) struct Drop {
    pub center: Vec2,
    pub radius_sq: f64,
}

impl Drop {
    /// Move an older point out to sqrt(r² + R²), inverted. The area of
    /// every annulus is unchanged. None means the new ink owns the point.
    #[inline]
    pub fn before(&self, p: Vec2) -> Option<Vec2> {
        let d = p - self.center;
        let r2 = d.dot(d);
        if r2 <= self.radius_sq {
            return None;
        }
        Some(self.center + d * (1.0 - self.radius_sq / r2).sqrt())
    }
}

/// A row of teeth swept across the bath. In straightened coordinates the
/// transverse position stays fixed, so the teeth's longitudinal pulls add.
#[derive(Clone)]
pub(super) struct Comb {
    origin: Vec2,
    across: Vec2,
    along: Vec2,
    profile: Vec<Vec2>,
    pull: f64,
    pitch: f64,
    reach: f64,
    half_width: f64,
}

impl Comb {
    pub fn pass(bath: &Marbling, s: &Source, header: &Header) -> Option<Self> {
        let (pitch, tine, width) = if s.tool.shape == Shape::Flat {
            (bath.comb_pitch, bath.comb_tine, bath.comb_width)
        } else if s.tool.stirs > 0.0 && s.tool.width >= 0.03 {
            (bath.rake_pitch, bath.rake_tine, bath.rake_width)
        } else {
            return None;
        };
        let start = s.route.at(0.0).0.to_vec2();
        let end = s.route.at(s.route.length).0.to_vec2();
        let delta = end - start;
        let length = delta.hypot();
        // Parallel teeth can follow a wavy track as long as the tool
        // sweeps all the way across the bath without doubling back.
        let spans = |a: f64, b: f64, side: f64| a.min(b) <= 1e-10 && a.max(b) >= side - 1e-10;
        if length == 0.0
            || !(spans(start.x, end.x, header.width) || spans(start.y, end.y, header.height))
        {
            return None;
        }
        let along = delta / length;
        let across = Vec2::new(-along.y, along.x);
        let profile: Vec<_> = s
            .route
            .vertices()
            .map(|p| {
                let q = p.to_vec2() - start;
                Vec2::new(q.dot(along), q.dot(across))
            })
            .collect();
        if profile.windows(2).any(|w| w[0].x >= w[1].x) {
            return None;
        }
        let mut engagement = 0.0;
        for i in 0..32 {
            let pressure = s.mark.pressure.at((i as f64 + 0.5) / 32.0);
            if pressure == 0.0 {
                return None;
            }
            engagement += pressure / 32.0;
        }
        let reach = bath.reach(tine);
        // Sum the two infinite geometric series on either side of p.
        let denominator = -(-pitch / reach).exp_m1();
        Some(Self {
            origin: start,
            along,
            across,
            profile,
            pull: length * engagement * reach / (width * denominator),
            pitch,
            reach,
            half_width: 0.5 * width,
        })
    }

    fn wave(&self, x: f64) -> f64 {
        if self.profile.len() == 2 {
            return 0.0;
        }
        let i = self.profile.partition_point(|p| p.x <= x);
        if i == 0 || i == self.profile.len() {
            return 0.0;
        }
        let a = self.profile[i - 1];
        let b = self.profile[i];
        a.y + (x - a.x) * (b.y - a.y) / (b.x - a.x)
    }

    pub fn before(&self, p: Vec2) -> Vec2 {
        // Straighten, pull back, then restore the wave at the new position.
        // Each operation is a shear with unit area determinant.
        let q = p - self.origin;
        let x = q.dot(self.along);
        let wave = self.wave(x);
        let d = (q.dot(self.across) - wave).rem_euclid(self.pitch);
        // Average the periodic exponential over the wet width of each
        // tooth. Integrate on either side of the nearest tooth at zero.
        let d = d.min(self.pitch - d);
        let primitive = |t: f64| {
            let u = t.abs();
            t.signum()
                * (-(-u / self.reach).exp_m1())
                * (1.0 + ((u - self.pitch) / self.reach).exp())
        };
        let travel = self.pull * (primitive(d + self.half_width) - primitive(d - self.half_width));
        p - self.along * travel + self.across * (self.wave(x - travel) - wave)
    }
}

/// A finite path requires the sideways return flow too. Jaffer (2018),
/// eq. 6, rotated to the direction of travel. Integrating in units of
/// tool displacement absorbs the time step into delta.
#[inline]
fn flow(offset: Vec2, delta: Vec2, inverse_reach: f64) -> Vec2 {
    let r2 = offset.dot(offset);
    if r2 == 0.0 {
        return delta;
    }
    let t = r2.sqrt() * inverse_reach;
    (delta * (1.0 - t) + offset * (t * offset.dot(delta) / r2)) * (-t).exp()
}

#[derive(Clone)]
struct Step {
    from: Vec2,
    delta: Vec2,
    inverse_reach: f64,
    cutoff_sq: f64,
}

impl Step {
    #[inline]
    fn before(&self, p: Vec2) -> Vec2 {
        let q = p - self.from;
        if q.dot(q) > self.cutoff_sq {
            return p;
        }
        // Fourth-order Runge-Kutta in the moving tool's frame. Even at
        // the center the velocity is finite and the point follows the tool.
        let v = self.delta;
        let velocity = |d| flow(d, v, self.inverse_reach);
        let a = velocity(q);
        let b = velocity(q + (a - v) * 0.5);
        let c = velocity(q + (b - v) * 0.5);
        let d = velocity(q + c - v);
        p + (a + (b + c) * 2.0 + d) / 6.0
    }
}

/// Skip whole pieces of a long path once the exponential tail is negligible.
#[derive(Clone)]
struct Piece {
    lower: Vec2,
    upper: Vec2,
    steps: Vec<Step>,
}

impl Piece {
    fn new() -> Self {
        let far = Vec2::new(f64::INFINITY, f64::INFINITY);
        Self {
            lower: far,
            upper: -far,
            steps: Vec::new(),
        }
    }

    fn add(&mut self, step: Step) {
        let r = step.cutoff_sq.sqrt();
        let p = step.from;
        self.lower.x = self.lower.x.min(p.x - r);
        self.lower.y = self.lower.y.min(p.y - r);
        self.upper.x = self.upper.x.max(p.x + r);
        self.upper.y = self.upper.y.max(p.y + r);
        self.steps.push(step);
    }

    fn contains(&self, p: Vec2) -> bool {
        p.x >= self.lower.x && p.y >= self.lower.y && p.x <= self.upper.x && p.y <= self.upper.y
    }
}

#[derive(Clone)]
pub(super) struct Stylus(Vec<Piece>);

impl Stylus {
    pub fn new(bath: &Marbling, s: &Source, cell: f64) -> Self {
        let length = s.route.length;
        let reach = |pressure| {
            // Map the brush's contact width to an effective immersed size.
            bath.reach((0.52 * track_width(s.tool, pressure)).clamp(0.0015, 0.010))
        };
        let mut pieces = vec![];
        let mut piece = Piece::new();
        let mut at = length;
        while at > 0.0 {
            let thickness = reach(s.mark.pressure.at(at / length));
            let next = (at - (0.6 * thickness).max(cell * 0.5)).max(0.0);
            let pressure = s.mark.pressure.at(0.5 * (at + next) / length);
            if pressure > 0.0 {
                let from = s.route.at(at).0.to_vec2();
                let delta = s.route.at(next).0.to_vec2() - from;
                let scale = reach(pressure);
                let cutoff = 11.0 * scale + (at - next);
                piece.add(Step {
                    from,
                    delta,
                    inverse_reach: scale.recip(),
                    cutoff_sq: cutoff * cutoff,
                });
                if piece.steps.len() == 16 {
                    pieces.push(piece);
                    piece = Piece::new();
                }
            }
            at = next;
        }
        if !piece.steps.is_empty() {
            pieces.push(piece);
        }
        Self(pieces)
    }

    pub fn before(&self, mut p: Vec2) -> Vec2 {
        for piece in &self.0 {
            if piece.contains(p) {
                for step in &piece.steps {
                    p = step.before(p);
                }
            }
        }
        p
    }
}
