//! Writes the flow-field test paintings: strokes that follow a field of
//! directions. They are ordinary painting files, kept in `examples/` and
//! performed again whenever the engine changes. Each is the same every time.
//!
//! `cargo run --release -p bottega-engine --example flow_field`

use std::f64::consts::{PI, TAU};
use std::{fs, path::Path};

use bottega_engine::{Kind, Library, VERSION, track_width};
use bottega_score::{BezPath, Header, Mark, Pressure, Preview, append, new_file};
use kurbo::{Point, Vec2};

const WIDTH: f64 = 0.4;
const HEIGHT: f64 = 0.3;
/// How far outside the canvas strokes may start, so that they also enter it.
const MARGIN: f64 = 0.04;
/// Distance between places where a stroke reads the field.
const STEP: f64 = 0.002;
/// How many of those become one point of its path.
const THINNING: usize = 4;

type Mix = &'static [(&'static str, f64)];

struct Plan {
    name: &'static str,
    seed: u64,
    /// Size of the field's features.
    swirl: f64,
    /// Directions are rounded to this, or smooth if 0.
    rounding: f64,
    /// Size of the color regions.
    region: f64,
    colors: &'static [Mix],
    layers: &'static [Layer],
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

const PLANS: [Plan; 3] = [
    // Long curves of close colors, which lead the eye.
    Plan {
        name: "flow-long",
        seed: 11,
        swirl: 0.16,
        rounding: 0.0,
        region: 0.07,
        colors: &[
            &[("phthalo-blue", 1.0), ("titanium-white", 2.0)],
            &[("ultramarine", 1.0), ("titanium-white", 1.0)],
            &[("phthalo-blue", 1.0), ("ivory-black", 1.0)],
            &[
                ("phthalo-blue", 1.0),
                ("yellow-ochre", 1.0),
                ("titanium-white", 6.0),
            ],
        ],
        layers: &[
            GROUND,
            Layer {
                tool: "round-hog",
                spacing: 0.012,
                length: (0.12, 0.26),
                load: 3.0e-7,
                pressure: (0.8, 0.2),
            },
        ],
    },
    // Short strokes like fur, with strong colors meeting.
    Plan {
        name: "flow-short",
        seed: 23,
        swirl: 0.11,
        rounding: 0.0,
        region: 0.09,
        colors: &[
            &[("cadmium-red", 1.0)],
            &[("cadmium-yellow", 3.0), ("titanium-white", 1.0)],
            &[("alizarin-crimson", 1.0), ("titanium-white", 1.0)],
            &[("burnt-sienna", 1.0)],
            &[("phthalo-blue", 1.0), ("cadmium-yellow", 8.0)],
        ],
        layers: &[
            GROUND,
            Layer {
                tool: "round-hog",
                spacing: 0.0095,
                length: (0.018, 0.035),
                load: 1.2e-7,
                pressure: (1.0, 0.1),
            },
        ],
    },
    // Directions in steps, so strokes cross and turn hard.
    Plan {
        name: "flow-angular",
        seed: 37,
        swirl: 0.13,
        rounding: PI / 4.0,
        region: 0.06,
        colors: &[
            &[("ivory-black", 1.0)],
            &[("titanium-white", 1.0)],
            &[("yellow-ochre", 1.0), ("titanium-white", 1.0)],
            &[("burnt-umber", 1.0), ("ultramarine", 1.0)],
        ],
        layers: &[
            GROUND,
            Layer {
                tool: "round-hog",
                spacing: 0.011,
                length: (0.05, 0.11),
                load: 2.5e-7,
                pressure: (0.9, 0.4),
            },
        ],
    },
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut library = Library::default();
    for (kind, folder) in [(Kind::Tool, "tools"), (Kind::Pigment, "pigments")] {
        for entry in fs::read_dir(root.join("configs").join(folder))? {
            let path = entry?.path();
            let name = path.file_stem().unwrap_or_default().to_string_lossy();
            library.add(kind, &name, &fs::read_to_string(&path)?)?;
        }
    }
    for plan in &PLANS {
        let marks = plan.marks(&library);
        let header = Header {
            engine: VERSION.to_owned(),
            support: "primed-canvas".to_owned(),
            medium: "oil".to_owned(),
            seed: plan.seed,
            constraints: true,
            width: WIDTH,
            height: HEIGHT,
            cell: 0.00015,
        };
        let text = append(&new_file(&header, [0xec, 0xe7, 0xda]), &marks);
        fs::write(
            root.join("examples").join(plan.name).with_extension("svg"),
            text,
        )?;
        println!("{}: {} marks", plan.name, marks.len());
    }
    Ok(())
}

impl Plan {
    fn marks(&self, library: &Library) -> Vec<(Mark, Preview)> {
        let mut random = Random(self.seed);
        let mut marks = Vec::new();
        for layer in self.layers {
            let tool = &library.tools[layer.tool];
            for start in scattered(layer.spacing, &mut random) {
                let length = random.between(layer.length);
                let path = self.trace(start, length);
                let pigments: Vec<(String, f64)> = self
                    .color(start, &mut random)
                    .iter()
                    .map(|&(name, parts)| (name.to_owned(), parts))
                    .collect();
                let (from, to) = layer.pressure;
                let preview = Preview {
                    color: library.mixture_color(&pigments),
                    width: track_width(tool, 0.5 * (from + to)),
                };
                let mark = Mark {
                    path,
                    tool: layer.tool.to_owned(),
                    pigments,
                    load: layer.load,
                    pressure: Pressure::new(vec![(0.0, from), (1.0, to)]).expect("in range"),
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
    fn color(&self, at: Point, random: &mut Random) -> Mix {
        let region = noise(self.seed ^ 0xc0, at.x / self.region, at.y / self.region);
        let count = self.colors.len();
        // Stretched, since noise seldom comes near 0 or 1.
        let place = ((region - 0.5) * 1.5 + 0.5).clamp(0.0, 0.999) * count as f64;
        let stray = usize::from(random.unit() < 0.12);
        self.colors[(place as usize + stray) % count]
    }
}

/// Places at least `spacing` apart, in no order, until no more fit.
fn scattered(spacing: f64, random: &mut Random) -> Vec<Point> {
    let mut places: Vec<Point> = Vec::new();
    let mut misses = 0;
    while misses < 2000 {
        let at = Point::new(
            random.between((-MARGIN, WIDTH + MARGIN)),
            random.between((-MARGIN, HEIGHT + MARGIN)),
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
