//! Flow-field paintings: strokes that follow a field of directions. They are
//! ordinary painting files, made without an agent. The same settings give the
//! same file, so the ones in `examples/` can be performed again whenever the
//! engine changes.

use std::f64::consts::{PI, TAU};

use anyhow::{Result, bail};
use bottega_engine::{Library, VERSION, track_width};
use bottega_score::{BezPath, Header, Mark, Pressure, Preview, append, new_file};
use kurbo::{Point, Vec2};

use crate::CANVAS;

/// How far outside the canvas strokes may start, so that they also enter it.
const MARGIN: f64 = 0.04;
/// Distance between places where a stroke reads the field.
const STEP: f64 = 0.002;
/// How many of those become one point of its path.
const THINNING: usize = 4;

/// Pigments and their parts.
#[derive(Debug, Clone)]
pub struct Mix(Vec<(String, f64)>);

struct Plan {
    seed: u64,
    /// Size of the field's features.
    swirl: f64,
    /// Directions are rounded to this, or smooth if 0.
    rounding: f64,
    /// Size of the color regions.
    region: f64,
    colors: Vec<Mix>,
    /// The ground, then the strokes on top.
    layers: [Layer; 2],
}

struct Layer {
    tool: &'static str,
    /// Least distance between the middles of strokes.
    spacing: f64,
    /// Shortest and longest stroke.
    length: (f64, f64),
    /// In cubic meters.
    load: f64,
    pressure: (f64, f64),
}

/// The large brush, laid close enough to cover the ground.
const GROUND: Layer = Layer {
    tool: "large-round-hog",
    spacing: 0.026,
    length: (0.08, 0.16),
    load: 1.2e-6,
    pressure: (0.9, 0.8),
};

fn colors(mixes: &[&str]) -> Vec<Mix> {
    let read = |text: &&str| mix(text).expect("the built-in mixes are valid");
    mixes.iter().map(read).collect()
}

impl Style {
    fn plan(self) -> Plan {
        let top = |spacing, length, load, pressure| Layer {
            tool: "round-hog",
            spacing,
            length,
            load,
            pressure,
        };
        match self {
            Self::Long => Plan {
                seed: 11,
                swirl: 0.16,
                rounding: 0.0,
                region: 0.07,
                colors: colors(&[
                    "phthalo-blue 1, titanium-white 2",
                    "ultramarine 1, titanium-white 1",
                    "phthalo-blue 1, ivory-black 1",
                    "phthalo-blue 1, yellow-ochre 1, titanium-white 6",
                ]),
                layers: [GROUND, top(0.012, (0.12, 0.26), 3.0e-7, (0.8, 0.2))],
            },
            Self::Short => Plan {
                seed: 23,
                swirl: 0.11,
                rounding: 0.0,
                region: 0.09,
                colors: colors(&[
                    "cadmium-red 1",
                    "cadmium-yellow 3, titanium-white 1",
                    "alizarin-crimson 1, titanium-white 1",
                    "burnt-sienna 1",
                    "phthalo-blue 1, cadmium-yellow 8",
                ]),
                layers: [GROUND, top(0.0095, (0.018, 0.035), 1.2e-7, (1.0, 0.1))],
            },
            Self::Angular => Plan {
                seed: 37,
                swirl: 0.13,
                rounding: PI / 4.0,
                region: 0.06,
                colors: colors(&[
                    "ivory-black 1",
                    "titanium-white 1",
                    "yellow-ochre 1, titanium-white 1",
                    "burnt-umber 1, ultramarine 1",
                ]),
                layers: [GROUND, top(0.011, (0.05, 0.11), 2.5e-7, (0.9, 0.4))],
            },
        }
    }
}

/// What to change about a style. Lengths are in millimeters.
#[derive(clap::Args)]
pub struct Changes {
    /// Any whole number. Each gives another composition
    #[arg(long)]
    seed: Option<u64>,
    /// Size of the curves, in millimeters
    #[arg(long, value_parser = length)]
    swirl: Option<f64>,
    /// Size of the patches of color, in millimeters
    #[arg(long, value_parser = length)]
    region: Option<f64>,
    /// Length of the strokes on top, in millimeters
    #[arg(long, value_parser = length)]
    length: Option<f64>,
    /// Distance between the strokes on top, in millimeters. Smaller is denser
    /// and slower
    #[arg(long, value_parser = clap::value_parser!(u32).range(4..=100))]
    spacing: Option<u32>,
    /// A paint mix, such as "phthalo-blue 1, titanium-white 3". Give it once
    /// for each color
    #[arg(long, value_parser = mix)]
    color: Vec<Mix>,
}

#[derive(Debug, Clone, Copy, Default, clap::ValueEnum)]
pub enum Style {
    /// Long curves of close colors
    #[default]
    Long,
    /// Short strokes like fur, strong colors meeting
    Short,
    /// Directions in steps, so strokes cross and turn hard
    Angular,
}

fn length(text: &str) -> Result<f64, String> {
    match text.parse() {
        Ok(value) if (5.0..=1000.0).contains(&value) => Ok(value),
        _ => Err("give a number of millimeters from 5 to 1000".to_owned()),
    }
}

fn mix(text: &str) -> Result<Mix, String> {
    text.split(',')
        .map(|pair| {
            let (name, parts) = pair.trim().split_once(' ').unwrap_or((pair.trim(), "1"));
            match parts.trim().parse() {
                Ok(parts) if parts > 0.0 && f64::is_finite(parts) => Ok((name.to_owned(), parts)),
                _ => Err(format!("{pair} is not a pigment and its parts")),
            }
        })
        .collect::<Result<_, _>>()
        .map(Mix)
}

/// A painting file in a style, with some of it changed.
pub fn painting(style: Style, changes: &Changes, library: &Library) -> Result<String> {
    let mut plan = style.plan();
    let meters = |millimeters: f64| millimeters / 1e3;
    plan.seed = changes.seed.unwrap_or(plan.seed);
    plan.swirl = changes.swirl.map_or(plan.swirl, meters);
    plan.region = changes.region.map_or(plan.region, meters);
    let top = &mut plan.layers[1];
    if let Some(length) = changes.length.map(meters) {
        // Long strokes need more paint to reach their ends.
        top.load *= length / (0.5 * (top.length.0 + top.length.1));
        top.length = (0.7 * length, 1.3 * length);
    }
    top.spacing = changes
        .spacing
        .map_or(top.spacing, |v| meters(f64::from(v)));
    if !changes.color.is_empty() {
        plan.colors.clone_from(&changes.color);
    }
    for (name, _) in plan.colors.iter().flat_map(|mix| &mix.0) {
        if !library.pigments.contains_key(name) {
            let known: Vec<_> = library.pigments.keys().map(String::as_str).collect();
            bail!(
                "there is no pigment named {name}; there are {}",
                known.join(", ")
            );
        }
    }

    let medium = "oil";
    let support = library.media[medium].default_surface.clone();
    let ground = library.surfaces[&support].color.srgb;
    let (width, height, cell) = CANVAS;
    let header = Header {
        engine: VERSION.to_owned(),
        support,
        medium: medium.to_owned(),
        seed: plan.seed,
        constraints: true,
        width,
        height,
        cell,
    };
    Ok(append(&new_file(&header, ground), &plan.marks(library)))
}

impl Plan {
    fn marks(&self, library: &Library) -> Vec<(Mark, Preview)> {
        let mut random = Random(self.seed);
        let mut marks = Vec::new();
        for layer in &self.layers {
            let tool = &library.tools[layer.tool];
            for start in scattered(layer.spacing, &mut random) {
                let length = random.between(layer.length);
                let path = self.trace(start, length);
                let pigments = self.color(start, &mut random).0.clone();
                let (from, to) = layer.pressure;
                let preview = Preview {
                    color: library.mixture_color(&pigments),
                    width: track_width(tool, 0.5 * (from + to)),
                    round: true,
                    bare: false,
                };
                let mark = Mark {
                    path,
                    tool: layer.tool.to_owned(),
                    brush: None,
                    pigments,
                    load: layer.load,
                    pressure: Pressure::new(vec![(0.0, from), (1.0, to)]).expect("in range"),
                    blends: true,
                    start: 0.0,
                };
                marks.push((mark, preview));
            }
        }
        marks
    }

    /// The direction at a place, from noise.
    fn direction(&self, at: Point) -> f64 {
        let angle = noise(self.seed, at.x / self.swirl, at.y / self.swirl) * 2.0 * TAU;
        if self.rounding > 0.0 {
            (angle / self.rounding).round() * self.rounding
        } else {
            angle
        }
    }

    /// Follows the field both ways from the middle of a stroke.
    fn trace(&self, middle: Point, length: f64) -> BezPath {
        let steps = (0.5 * length / STEP).round().max(1.0) as usize;
        let walk = |way: f64| {
            let mut at = middle;
            let mut points = Vec::new();
            for _ in 0..steps {
                at += way * STEP * Vec2::from_angle(self.direction(at));
                points.push(at);
            }
            points
        };
        let mut points = walk(-1.0);
        points.reverse();
        points.push(middle);
        points.extend(walk(1.0));

        let last = points[points.len() - 1];
        let points: Vec<Point> = points.into_iter().step_by(THINNING).collect();

        // Curves from midpoint to midpoint, which keeps the line smooth.
        let mut path = BezPath::new();
        path.move_to(points[0]);
        for pair in points[1..].windows(2) {
            path.quad_to(pair[0], pair[0].midpoint(pair[1]));
        }
        path.line_to(last);
        path
    }

    /// Mostly the color of the region a stroke starts in, sometimes the next.
    fn color(&self, at: Point, random: &mut Random) -> &Mix {
        let region = noise(self.seed ^ 0xc0, at.x / self.region, at.y / self.region);
        let count = self.colors.len();
        // Stretched, since noise seldom comes near 0 or 1.
        let place = ((region - 0.5) * 1.5 + 0.5).clamp(0.0, 0.999) * count as f64;
        let stray = usize::from(random.unit() < 0.12);
        &self.colors[(place as usize + stray) % count]
    }
}

/// Places at least `spacing` apart, in no order, until no more fit.
fn scattered(spacing: f64, random: &mut Random) -> Vec<Point> {
    let mut places: Vec<Point> = Vec::new();
    let mut misses = 0;
    while misses < 2000 {
        let at = Point::new(
            random.between((-MARGIN, CANVAS.0 + MARGIN)),
            random.between((-MARGIN, CANVAS.1 + MARGIN)),
        );
        if places.iter().all(|other| other.distance(at) >= spacing) {
            places.push(at);
            misses = 0;
        } else {
            misses += 1;
        }
    }
    places
}

struct Random(u64);

impl Random {
    /// From 0 to 1.
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        (hash(self.0) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn between(&mut self, (from, to): (f64, f64)) -> f64 {
        from + (to - from) * self.unit()
    }
}

/// SplitMix64's finalizer.
fn hash(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Smooth noise from 0 to 1, with one feature per unit of distance.
fn noise(seed: u64, x: f64, y: f64) -> f64 {
    let (x0, y0) = (x.floor(), y.floor());
    let ease = |t: f64| t * t * (3.0 - 2.0 * t);
    let corner = |dx: f64, dy: f64| {
        let cell = ((x0 + dx) as i64 as u64) << 32 ^ ((y0 + dy) as i64 as u64 & 0xffff_ffff);
        (hash(hash(seed) ^ cell) >> 11) as f64 / (1u64 << 53) as f64
    };
    let (tx, ty) = (ease(x - x0), ease(y - y0));
    let top = corner(0.0, 0.0) * (1.0 - tx) + corner(1.0, 0.0) * tx;
    let bottom = corner(0.0, 1.0) * (1.0 - tx) + corner(1.0, 1.0) * tx;
    top * (1.0 - ty) + bottom * ty
}
