//! Strokes that fill an area, following directions the painter gives.
//!
//! Lines are traced through the area side by side, each about as far from the last as
//! the painter asks, and cut into strokes. All of it is in millimeters.

use std::collections::HashMap;

use kurbo::{Affine, BezPath, PathEl, Point, Vec2};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::chance::{Random, hash};
use crate::mixes::Recipe;
use crate::passage::{Stroke, Touch, through};

/// Most strokes of one fill, which keeps a call from taking minutes.
const MOST: usize = 400;
/// Least spacing and length, in millimeters.
const LEAST_SPACING: f64 = 1.0;
const LEAST_LENGTH: f64 = 2.0;
/// Lines that come closer to another than this share of the spacing end there.
const TOO_NEAR: f64 = 0.6;
/// Once no more lines fit, gaps this wide between them get one too, as a share of the
/// spacing on each side.
const GAPS: f64 = 0.75;
/// Strokes shorter than this share of the length are left out, unless all are. They
/// would be dots in the corners.
const STUBS: f64 = 0.25;
/// How much spacing and length vary from stroke to stroke, as shares. By eye.
const SPACING_VARIES: f64 = 0.15;
const LENGTH_VARIES: f64 = 0.25;
/// How far strokes sway to the side, as a share of the spacing. By eye.
const SWAYS: f64 = 0.12;
/// How far a stroke strays at the loosest: its angle to either side in degrees, its
/// length as a share either way, its place as a share of the spacing across it and of its
/// length along it, and its pressure as a share off. By eye.
const LOOSE_ANGLE: f64 = 50.0;
const LOOSE_LENGTH: f64 = 0.6;
const LOOSE_ACROSS: f64 = 0.8;
const LOOSE_ALONG: f64 = 0.5;
const LOOSE_PRESSURE: f64 = 0.5;
/// The least and most that strokes move toward the middle of their clump, as a share of
/// the way, and how often they take the paint it leans to. By eye.
const GATHERS: (f64, f64) = (0.1, 0.55);
const LEANS: f64 = 0.65;
/// Where strokes and the edge run closer than this to the same way, the strokes
/// nearest the edge follow it, in degrees. By eye.
const FOLLOWS: f64 = 35.0;
/// How far paint that covers reaches past the outline, as a share of half the brush's
/// width, so that no gap shows between areas that share a border. By eye.
const PAST: f64 = 0.08;
/// Corners that turn by more than this stay sharp where a stroke runs around the area,
/// in degrees.
const SHARP: f64 = 35.0;
/// How finely the outline is followed, in millimeters.
const FINE: f64 = 0.5;
/// How far inside the edge its lines begin, in millimeters, so that rounding does not
/// put them outside.
const EDGE: f64 = 0.01;
/// How far the sides of a curved outline stray from the curve, at most, in millimeters.
const FLAT: f64 = 0.02;
/// Distance between the points of a stroke, at most, in millimeters.
const POINTS: f64 = 12.0;

/// An area filled with strokes side by side. The studio places them and varies
/// them a little, as a hand would. The same group always gives the same strokes, so
/// what a preview shows is what will be painted.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fill {
    /// Corners of the area as [x, y] in millimeters, at least three, in order around it.
    /// Paint keeps to it, but for a hair, so areas may share a border. Corners may lie off the canvas, which is how to
    /// fill up to its border.
    pub area: Vec<[f64; 2]>,
    /// True to bend the outline smoothly through the corners, for petals, clouds and other
    /// round shapes: six to ten points are enough. Give a point twice where it should stay
    /// sharp, such as the tip of a leaf. Without it the sides are straight.
    #[serde(default)]
    pub curved: bool,
    /// Which way the strokes go: one angle in degrees for all of them, or a list of
    /// angles at places, such as [{"at": [0, 80], "angle": 10}, {"at": [400, 80],
    /// "angle": -20}], between which they turn gradually. 0 goes right, 90 down, 180
    /// left, -90 up.
    pub directions: Directions,
    /// Distance between neighboring strokes, in millimeters. About half the
    /// brush's width covers; more than its width leaves gaps, as in hatching.
    pub spacing: f64,
    /// Length of a stroke, in millimeters, about. Strokes are cut shorter at the edge.
    pub length: f64,
    /// How hard the brush is pressed, from 0 to 1: one number, or a list spread
    /// evenly along each stroke, such as [0.9, 0.3].
    pub pressure: Touch,
    /// Paints for broken color, such as [{"sea": 1}, {"sea": 3, "sand": 1}], in
    /// place of the group's pigments: each stroke takes one of them by chance. One that is
    /// listed twice is taken twice as often.
    #[serde(default)]
    pub paints: Vec<Recipe>,
    /// Whether strokes first run around the area just inside its outline, which gives a
    /// clean edge. Without it, strokes that meet the outline end there with the shape of the
    /// brush.
    #[serde(default)]
    pub edge: bool,
    /// How freely each stroke strays from its neighbors, from 0 to 1, in angle, length,
    /// place and pressure. 0 is even, as for hatching or a calm sky; about 0.5 suits leaves
    /// and grass.
    #[serde(default)]
    pub loose: f64,
    /// Gathers the strokes into clumps about this far apart, in millimeters, with thinner
    /// places between, as in foliage. Each clump leans to one of the paints, so list some
    /// lighter and some darker. Leave out for none.
    #[serde(default)]
    pub clumps: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(
    untagged,
    expecting = "directions must be an angle, or a list such as [{\"at\": [0, 80], \"angle\": 10}]"
)]
pub enum Directions {
    Even(f64),
    AtPlaces(Vec<Direction>),
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Direction {
    /// [x, y] in millimeters.
    pub at: [f64; 2],
    /// In degrees.
    pub angle: f64,
}

impl Directions {
    /// Every angle it names, in degrees.
    pub fn angles(&self) -> Vec<f64> {
        match self {
            Self::Even(angle) => vec![*angle],
            Self::AtPlaces(places) => places.iter().map(|d| d.angle).collect(),
        }
    }

    /// The way strokes go at a place. Nearer directions count for more.
    fn at(&self, place: Point) -> Vec2 {
        let way = |degrees: f64| Vec2::from_angle(degrees.to_radians());
        let places = match self {
            Self::Even(angle) => return way(*angle),
            Self::AtPlaces(places) => places,
        };
        let weigh =
            |d: &Direction| 1.0 / (Point::new(d.at[0], d.at[1]).distance_squared(place) + 1e-3);
        let sum: Vec2 = places
            .iter()
            .map(|d| way(d.angle) * weigh(d))
            .fold(Vec2::ZERO, |a, b| a + b);
        let all: f64 = places.iter().map(weigh).sum();
        if sum.hypot() > 1e-3 * all {
            return sum.normalize();
        }
        // Opposite ways cancel, so the nearest decides.
        let nearest = places.iter().max_by(|a, b| weigh(a).total_cmp(&weigh(b)));
        nearest.map_or(Vec2::new(1.0, 0.0), |d| way(d.angle))
    }
}

/// How far a brush reaches from the middle of its stroke, in millimeters.
pub struct Reach {
    /// To either side of the strokes.
    pub aside: f64,
    /// Any way at all.
    pub farthest: f64,
}

impl Reach {
    /// The same to every side, or never farther than to the side.
    pub fn even(aside: f64) -> Self {
        Self {
            aside,
            farthest: aside,
        }
    }
}

/// Where the middle of a brush may go.
struct Area {
    corners: Vec<Point>,
    /// Distance it keeps from the outline.
    inset: f64,
    /// Whether strokes leave gaps between them.
    open: bool,
}

impl Area {
    fn sides(&self) -> impl Iterator<Item = (Point, Point)> {
        let next = self.corners.iter().cycle().skip(1);
        self.corners.iter().copied().zip(next.copied())
    }

    /// The way around it for the middle of a brush: one or more runs of places, some
    /// distance apart. One that closes ends where it begins.
    fn outline(&self) -> Vec<Vec<Point>> {
        let sides: Vec<(Point, Point)> = self.sides().filter(|(a, b)| a != b).collect();
        let area: f64 = sides
            .iter()
            .map(|(a, b)| a.to_vec2().cross(b.to_vec2()))
            .sum();
        // The inside is to the same hand all the way around.
        let inward = |(a, b): (Point, Point)| {
            (b - a).normalize().turn_90() * area.signum() * (self.inset + EDGE)
        };
        let mut places: Vec<Point> = Vec::new();
        for (index, &side) in sides.iter().enumerate() {
            let (along, next) = (side.1 - side.0, sides[(index + 1) % sides.len()]);
            let count = (along.hypot() / FINE).ceil() as usize;
            let all =
                (0..=count).map(|k| side.0 + along * (k as f64 / count as f64) + inward(side));
            places.extend(all.filter(|&place| self.holds(place)));
            // Around a corner that points inward, at the same distance.
            if along.cross(next.1 - next.0) * area < 0.0 {
                let out = inward(side) + inward(next);
                let around = side.1 + out.normalize() * (self.inset + EDGE);
                places.extend(Some(around).filter(|&place| self.holds(place)));
            }
        }
        // Where the area narrows too much for the brush, it lifts and goes on beyond.
        let joined = |a: Point, b: Point| {
            a.distance(b) < 2.0 * FINE || self.holds(a.midpoint(b)) || a.distance(b) < self.inset
        };
        let mut runs: Vec<Vec<Point>> = Vec::new();
        for place in places {
            match runs.last_mut() {
                Some(run) if joined(run[run.len() - 1], place) => run.push(place),
                _ => runs.push(vec![place]),
            }
        }
        if let [run] = &mut runs[..]
            && joined(run[run.len() - 1], run[0])
        {
            run.push(run[0]);
        }
        // Far enough apart for a smooth stroke, but for the corners.
        runs.iter().map(|run| thinned(run)).collect()
    }

    /// The place on a side that is nearest to another place.
    fn nearest((a, b): (Point, Point), place: Point) -> Point {
        let side = b - a;
        if side.hypot2() == 0.0 {
            return a;
        }
        a + side * ((place - a).dot(side) / side.hypot2()).clamp(0.0, 1.0)
    }

    /// The edge nearest to a place: which way it runs, and how far it is from where the
    /// middle of the brush may go.
    fn edge(&self, place: Point) -> (Vec2, f64) {
        let inward = self.sides().map(|side| place - Self::nearest(side, place));
        let inward = inward.min_by(|a, b| a.hypot2().total_cmp(&b.hypot2()));
        let inward = inward.unwrap_or_default();
        (inward.normalize().turn_90(), inward.hypot() - self.inset)
    }

    /// `way`, turned to run along `edge` if the two are nearly the same.
    fn along(way: Vec2, edge: Vec2) -> Option<Vec2> {
        let along = edge * edge.dot(way).signum();
        (along.dot(way) > FOLLOWS.to_radians().cos()).then_some(along)
    }

    fn holds(&self, place: Point) -> bool {
        let mut inside = false;
        for (a, b) in self.sides() {
            if Self::nearest((a, b), place).distance(place) < self.inset {
                return false;
            }
            if (a.y > place.y) != (b.y > place.y)
                && place.x < a.x + (place.y - a.y) / (b.y - a.y) * (b.x - a.x)
            {
                inside = !inside;
            }
        }
        inside
    }
}

/// Places on the lines so far, in squares as wide as the spacing.
struct Lines {
    spacing: f64,
    places: HashMap<(i64, i64), Vec<Point>>,
}

impl Lines {
    fn square(&self, place: Point) -> (i64, i64) {
        let at = |v: f64| (v / self.spacing).floor() as i64;
        (at(place.x), at(place.y))
    }

    fn add(&mut self, line: &[Point]) {
        for &place in line {
            let square = self.square(place);
            self.places.entry(square).or_default().push(place);
        }
    }

    /// Whether no line comes nearer than a share of the spacing.
    fn clear(&self, place: Point, share: f64) -> bool {
        let (x, y) = self.square(place);
        let near = (x - 1..=x + 1).flat_map(|x| (y - 1..=y + 1).map(move |y| (x, y)));
        near.filter_map(|square| self.places.get(&square))
            .flatten()
            .all(|other| other.distance(place) >= share * self.spacing)
    }
}

/// The place halfway from a stroke's start to its end.
fn middle(stroke: &Stroke) -> Point {
    let [from, to] = [stroke.points.first(), stroke.points.last()]
        .map(|end| end.map_or(Point::ZERO, |&[x, y]| Point::new(x, y)));
    from.midpoint(to)
}

/// A tuft of strokes.
#[derive(Debug, Clone, Copy)]
struct Clump {
    middle: Point,
    /// How far strokes move toward its middle, as a share of the way.
    gathers: f64,
    /// The paint it leans to, as a place from 0 to 1 in their list.
    leans: f64,
}

fn nearest(clumps: &[Clump], place: Point) -> Option<Clump> {
    let away = |clump: &Clump| clump.middle.distance_squared(place);
    let nearest = clumps.iter().min_by(|a, b| away(a).total_cmp(&away(b)));
    nearest.copied()
}

/// Whether the way turns sharply at a place.
fn turns(before: Point, at: Point, after: Point) -> bool {
    let (from, to) = ((at - before).normalize(), (after - at).normalize());
    from.dot(to) < SHARP.to_radians().cos()
}

/// Every place where the run turns, and others at most as far apart as the points of a
/// stroke.
fn thinned(run: &[Point]) -> Vec<Point> {
    let mut kept: Vec<Point> = Vec::new();
    for (index, &place) in run.iter().enumerate() {
        let bends =
            index == 0 || index + 1 == run.len() || run[index - 1].distance(place) < 1e-9 || {
                let (from, to) = (place - run[index - 1], run[index + 1] - place);
                from.cross(to).abs() > 1e-3 * from.hypot() * to.hypot()
            };
        let far = kept
            .last()
            .is_none_or(|last| last.distance(place) >= POINTS);
        let apart = kept.last().is_none_or(|last| last.distance(place) > 1e-6);
        if apart && (bends || far) {
            kept.push(place);
        }
    }
    kept
}

impl Fill {
    /// What its chance goes by. The fields are named one by one, since a field more would
    /// move the strokes of every fill.
    pub fn chance(&self) -> String {
        let Self {
            area,
            curved: _,
            directions,
            spacing,
            length,
            pressure,
            paints,
            edge,
            loose,
            clumps,
        } = self;
        format!(
            "Fill {{ area: {area:?}, directions: {directions:?}, spacing: {spacing:?}, \
             length: {length:?}, pressure: {pressure:?}, paints: {paints:?}, edge: {edge:?}, \
             loose: {loose:?}, clumps: {clumps:?} }}"
        )
    }

    /// The outline as straight sides, short ones where it is curved.
    fn corners(&self) -> Vec<Point> {
        let corners: Vec<Point> = self.area.iter().map(|&[x, y]| Point::new(x, y)).collect();
        let count = corners.len();
        if !self.curved {
            return corners;
        }
        // Once around, and a corner more at each end for the curves to come from and go to.
        let around: Vec<Point> = (0..count + 3)
            .map(|index| corners[(index + count - 1) % count])
            .collect();
        let mut path = BezPath::new();
        path.move_to(corners[0]);
        for curve in &through(&around)[1..=count] {
            path.curve_to(curve.p1, curve.p2, curve.p3);
        }
        let mut sides = Vec::new();
        kurbo::flatten(path, FLAT, |part| {
            if let PathEl::MoveTo(place) | PathEl::LineTo(place) = part
                && sides.last() != Some(&place)
            {
                sides.push(place);
            }
        });
        sides.pop();
        sides
    }

    /// The strokes, for a brush that reaches this far at a pressure.
    /// `name` is all that the painter wrote of the group, and `seed` the painting's.
    pub fn strokes(
        &self,
        reach: impl Fn(f64) -> Reach,
        canvas: [f64; 2],
        name: &str,
        seed: u64,
    ) -> Result<Vec<Stroke>, String> {
        let pressures = match &self.pressure {
            Touch::Even(value) => vec![*value],
            Touch::PerPoint(values) => values.clone(),
        };
        let hardest = pressures.iter().copied().fold(0.0, f64::max);
        if pressures.iter().any(|p| !(0.0..=1.0).contains(p)) || hardest <= 0.0 {
            return Err(".pressure: must be from 0 to 1, and above 0 somewhere".to_owned());
        }
        let [width, height] = canvas;
        let far = |at: f64, side: f64| !(-side..=2.0 * side).contains(&at);
        if self.area.len() < 3 {
            return Err(".area: give at least three corners".to_owned());
        }
        if let Some(index) = self
            .area
            .iter()
            .position(|&[x, y]| far(x, width) || far(y, height))
        {
            return Err(format!(
                ".area[{index}]: it is too far off the canvas, which is {width:.0} x {height:.0} mm"
            ));
        }
        for (field, value, least) in [
            ("spacing", self.spacing, LEAST_SPACING),
            ("length", self.length, LEAST_LENGTH),
        ] {
            if !(value >= least && value.is_finite()) {
                return Err(format!(".{field}: must be at least {least} mm"));
            }
        }
        if !(0.0..=1.0).contains(&self.loose) {
            return Err(".loose: must be from 0 to 1".to_owned());
        }
        if let Some(apart) = self.clumps
            && !(apart >= self.spacing && apart.is_finite())
        {
            return Err(".clumps: must be at least the spacing, or nothing gathers".to_owned());
        }
        let angles = self.directions.angles();
        if angles.is_empty() || angles.iter().any(|a| a.abs() > 360.0) {
            return Err(".directions: give at least one angle, each from -360 to 360".to_owned());
        }

        let Reach { aside, farthest } = reach(hardest);
        let open = self.spacing > 2.0 * aside;
        let past = if open { 0.0 } else { PAST };
        let area = Area {
            corners: self.corners(),
            inset: farthest * (1.0 - past),
            open,
        };
        let mut random = Random(
            name.bytes()
                .fold(hash(seed), |sum, byte| hash(sum ^ u64::from(byte))),
        );
        let lines = self.lines(&area, &mut random);
        if lines.is_empty() {
            return Err(format!(
                ".area: too narrow for this brush, which is {:.1} mm wide at this pressure; take \
                 a smaller one or press less",
                2.0 * farthest
            ));
        }
        let mut pieces = Vec::new();
        for line in &lines {
            pieces.extend(self.cut(line, if open { farthest } else { 0.0 }, &mut random));
        }
        let least = STUBS * self.length / self.step();
        if pieces.iter().any(|piece| piece.len() as f64 > least) {
            pieces.retain(|piece| piece.len() as f64 > least);
        }
        let mut strokes: Vec<Stroke> = pieces
            .iter()
            .map(|piece| self.stroke(piece, &area, &pressures, &mut random))
            .collect();
        let clumps = self.clumps(&area, &mut random);
        for stroke in &mut strokes {
            self.stray(stroke, &area, &clumps, &mut random);
        }
        let edges = if self.edge {
            self.edges(&area, hardest, &mut random)
        } else {
            Vec::new()
        };
        // An area may reach past the border, and paint beyond it is lost.
        let shows = |stroke: &Stroke| {
            let within = |axis: usize, side: f64| {
                let all = stroke.points.iter().map(|point| point[axis]);
                let (low, high) = all.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
                    (a.min(v), b.max(v))
                });
                high + farthest > 0.0 && low - farthest < side
            };
            within(0, width) && within(1, height)
        };
        strokes.retain(shows);
        let edges: Vec<Stroke> = edges.into_iter().filter(shows).collect();
        if strokes.is_empty() && edges.is_empty() {
            return Err(".area: it lies off the canvas".to_owned());
        }
        if strokes.len() + edges.len() > MOST {
            return Err(format!(
                ": it would take {} strokes, and {MOST} is the most; use more spacing, longer \
                 strokes or a smaller area",
                strokes.len() + edges.len()
            ));
        }
        // In no order, or each would overlap the last the same way.
        for index in (1..strokes.len()).rev() {
            let other = (random.unit() * (index + 1) as f64) as usize;
            strokes.swap(index, other.min(index));
        }
        let mut strokes = [edges, strokes].concat();
        if !self.paints.is_empty() {
            for stroke in &mut strokes {
                let mut pick = random.unit();
                if let Some(clump) = nearest(&clumps, middle(stroke))
                    && random.unit() < LEANS
                {
                    pick = clump.leans;
                }
                let pick = (pick * self.paints.len() as f64) as usize;
                stroke.paint = self.paints.get(pick).cloned();
            }
        }
        Ok(strokes)
    }

    /// The clumps in an area.
    fn clumps(&self, area: &Area, random: &mut Random) -> Vec<Clump> {
        let Some(apart) = self.clumps else {
            return Vec::new();
        };
        let mut clumps: Vec<Clump> = Vec::new();
        // Tried in any order, so that they stand in no rows.
        let mut places = self.starts(area);
        for index in (1..places.len()).rev() {
            let other = (random.unit() * (index + 1) as f64) as usize;
            places.swap(index, other.min(index));
        }
        for place in places {
            let room = random.between((0.7, 1.1)) * apart;
            if clumps
                .iter()
                .all(|other| other.middle.distance(place) > room)
            {
                clumps.push(Clump {
                    middle: place,
                    gathers: random.between(GATHERS),
                    leans: random.unit(),
                });
            }
        }
        clumps
    }

    /// Lets a stroke stray from its even place, as far as the area allows.
    fn stray(&self, stroke: &mut Stroke, area: &Area, clumps: &[Clump], random: &mut Random) {
        if self.loose <= 0.0 && clumps.is_empty() {
            return;
        }
        let mut free = || self.loose * random.between((-1.0, 1.0));
        let turn = Affine::rotate((free() * LOOSE_ANGLE).to_radians())
            * Affine::scale(1.0 + free() * LOOSE_LENGTH);
        let (across, along, lighter) = (free(), free(), free().abs());
        let from = middle(stroke);
        let way = self.way(from, area);
        let mut to = from
            + way.turn_90() * (across * LOOSE_ACROSS * self.spacing)
            + way * (along * LOOSE_ALONG * self.length);
        if let Some(clump) = nearest(clumps, from) {
            to += (clump.middle - from) * clump.gathers;
        }
        // Halfway if all the way would leave the area, and so on.
        for share in [1.0, 0.5, 0.25] {
            let moved: Vec<Point> = stroke
                .points
                .iter()
                .map(|&[x, y]| {
                    let even = Point::new(x, y);
                    let strayed = to + (turn * (even - from).to_point()).to_vec2();
                    even.lerp(strayed, share)
                })
                .collect();
            if moved.iter().all(|&place| area.holds(place)) {
                stroke.points = moved.iter().map(|p| [p.x, p.y]).collect();
                break;
            }
        }
        let eased = |pressure: f64| pressure * (1.0 - lighter * LOOSE_PRESSURE);
        stroke.pressure = match &stroke.pressure {
            Touch::Even(pressure) => Touch::Even(eased(*pressure)),
            Touch::PerPoint(all) => Touch::PerPoint(all.iter().copied().map(eased).collect()),
        };
    }

    /// Strokes around the area, as near its outline as the brush may come.
    fn edges(&self, area: &Area, pressure: f64, random: &mut Random) -> Vec<Stroke> {
        let mut strokes: Vec<Stroke> = Vec::new();
        for run in area.outline() {
            let (mut points, mut long): (Vec<Point>, f64) = (Vec::new(), 0.0);
            let mut most = self.length * random.between((0.4, 1.2));
            for (index, &at) in run.iter().enumerate() {
                let before = points.last().copied();
                long += before.map_or(0.0, |before| at.distance(before));
                points.push(at);
                let last = index + 1 == run.len();
                if long >= most || last {
                    if long > 0.0 || strokes.is_empty() {
                        strokes.push(Stroke {
                            points: points.iter().map(|p| [p.x, p.y]).collect(),
                            pressure: Touch::Even(pressure),
                            circles: None,
                            paint: None,
                        });
                    }
                    (points, long) = (vec![at], 0.0);
                    most = self.length * random.between((1.0 - LENGTH_VARIES, 1.0 + LENGTH_VARIES));
                } else if run[index + 1] != at
                    && before.is_some_and(|b| turns(b, at, run[index + 1]))
                {
                    points.push(at);
                }
            }
        }
        strokes
    }

    /// The way strokes go at a place. Hatching ends at the edge, but paint that covers
    /// follows it, or wedges along it would stay bare.
    fn way(&self, place: Point, area: &Area) -> Vec2 {
        let way = self.directions.at(place);
        let (edge, far) = area.edge(place);
        if area.open || far >= self.spacing {
            return way;
        }
        let near = 1.0 - (far / self.spacing).max(0.0);
        Area::along(way, edge).map_or(way, |along| (way.lerp(along, near)).normalize())
    }

    /// How far apart the places on a line are.
    fn step(&self) -> f64 {
        (self.spacing / 3.0).clamp(0.3, 2.0)
    }

    /// Lines side by side through the whole area.
    fn lines(&self, area: &Area, random: &mut Random) -> Vec<Vec<Point>> {
        let mut taken = Lines {
            spacing: self.spacing,
            places: HashMap::new(),
        };
        let mut lines: Vec<Vec<Point>> = Vec::new();
        let mut done = 0;
        let starts = self.starts(area);
        let first = starts.iter().map(|&start| (start, 1.0));
        for (start, clear) in first.chain(starts.iter().map(|&start| (start, GAPS))) {
            if !taken.clear(start, clear) {
                continue;
            }
            let line = self.trace(start, area, &taken);
            taken.add(&line);
            lines.push(line);
            // Each line has neighbors on both sides, and so on until none fit.
            while done < lines.len() {
                let line = lines[done].clone();
                done += 1;
                for side in [1.0, -1.0] {
                    for &place in &line {
                        let vary = random.between((1.0, 1.0 + SPACING_VARIES));
                        let across = self.way(place, area).turn_90() * side;
                        let beside = place + across * self.spacing * vary;
                        if area.holds(beside) && taken.clear(beside, 0.99) {
                            let next = self.trace(beside, area, &taken);
                            taken.add(&next);
                            lines.push(next);
                        }
                    }
                }
            }
        }
        lines
    }

    /// Places all over the area where a line may begin: along the edges that strokes
    /// follow, then the middle, then the rest.
    fn starts(&self, area: &Area) -> Vec<Point> {
        let of = |pick: fn(f64, f64) -> f64, from: f64| {
            let all = area.corners.iter();
            all.fold(Point::new(from, from), |a, b| {
                Point::new(pick(a.x, b.x), pick(a.y, b.y))
            })
        };
        let (low, high) = (of(f64::min, f64::INFINITY), of(f64::max, f64::NEG_INFINITY));
        let apart = 0.5 * self.spacing;
        let count = |from: f64, to: f64| ((to - from) / apart) as usize + 1;
        let (columns, rows) = (count(low.x, high.x), count(low.y, high.y));
        let mut starts: Vec<Point> = (0..rows)
            .flat_map(|row| (0..columns).map(move |column| (row, column)))
            .map(|(row, column)| low + Vec2::new(column as f64 + 0.5, row as f64 + 0.5) * apart)
            .filter(|&place| area.holds(place))
            .collect();
        let middle = low.midpoint(high);
        let nearest = (0..starts.len()).min_by(|&a, &b| {
            let away = |index: usize| starts[index].distance_squared(middle);
            away(a).total_cmp(&away(b))
        });
        if let Some(nearest) = nearest {
            starts.swap(0, nearest);
        }
        if area.open {
            return starts;
        }
        let edges = area.sides().flat_map(|(a, b)| {
            let side = b - a;
            let count = (side.hypot() / apart) as usize + 1;
            let inward = side.turn_90() / side.hypot().max(1e-9) * (area.inset + EDGE);
            (0..count).flat_map(move |index| {
                let on = a + side * ((index as f64 + 0.5) / count as f64);
                [on + inward, on - inward]
            })
        });
        let follows = |&place: &Point| {
            let way = self.directions.at(place);
            area.holds(place) && Area::along(way, area.edge(place).0).is_some()
        };
        edges.filter(follows).chain(starts).collect()
    }

    /// Follows the directions both ways from a place until the area ends or
    /// another line is near.
    fn trace(&self, start: Point, area: &Area, taken: &Lines) -> Vec<Point> {
        let step = self.step();
        let walk = |way: f64| {
            let mut at = start;
            let mut line: Vec<Point> = Vec::new();
            // Long enough for any line, and a spiral still ends.
            while line.len() < 4000 {
                // By the direction halfway, which keeps curves true.
                let half = at + self.way(at, area) * 0.5 * step * way;
                let next = at + self.way(half, area) * step * way;
                let round = (3.0 * self.spacing / step) as usize;
                let own = &line[..line.len().saturating_sub(round)];
                let returns = own
                    .iter()
                    .any(|p| p.distance(next) < TOO_NEAR * self.spacing);
                if returns || !area.holds(next) || !taken.clear(next, TOO_NEAR) {
                    break;
                }
                line.push(next);
                at = next;
            }
            line
        };
        let mut line = walk(-1.0);
        line.reverse();
        line.push(start);
        line.extend(walk(1.0));
        line
    }

    /// Cuts a line into pieces about as long as a stroke. Strokes that do not touch their
    /// neighbors at the side do not touch those ahead either, as in hatching: for them,
    /// `apart` is how far the brush reaches past their ends. Otherwise it is 0.
    fn cut(&self, line: &[Point], apart: f64, random: &mut Random) -> Vec<Vec<Point>> {
        let each = (self.length / self.step()).max(1.0);
        let steps = line.len() - 1;
        let mut ends = vec![0];
        // Begins partway, so that the cuts of neighbors do not line up.
        let mut at = each * random.between((0.4, 1.2));
        while at + 0.4 * each < steps as f64 {
            ends.push(at.round().max(1.0) as usize);
            at += each * random.between((1.0 - LENGTH_VARIES, 1.0 + LENGTH_VARIES));
        }
        ends.push(steps);
        ends.dedup();
        if ends.len() == 1 {
            return vec![line.to_vec()];
        }
        let short = (1.3 * apart / self.step()) as usize;
        let pieces = ends.windows(2).filter_map(|ends| {
            let from = ends[0] + if ends[0] > 0 { short } else { 0 };
            let to = ends[1].checked_sub(if ends[1] < steps { short } else { 0 })?;
            (from < to).then(|| line[from..=to].to_vec())
        });
        pieces.collect()
    }

    fn stroke(
        &self,
        piece: &[Point],
        area: &Area,
        pressures: &[f64],
        random: &mut Random,
    ) -> Stroke {
        let long = (piece.len() - 1) as f64 * self.step();
        let count = ((long / POINTS).ceil() as usize + 1)
            .max(pressures.len())
            .max(3);
        let count = if piece.len() == 1 { 1 } else { count };
        // To one side and back, or across.
        let sways = [(); 3].map(|()| SWAYS * self.spacing * random.between((-1.0, 1.0)));
        let points = (0..count).map(|index| {
            let part = index as f64 / (count - 1).max(1) as f64;
            let at = part * (piece.len() - 1) as f64;
            let before = at.floor() as usize;
            let after = (before + 1).min(piece.len() - 1);
            let place = piece[before].lerp(piece[after], at.fract());
            let across = self.way(place, area).turn_90();
            let sway = if part < 0.5 {
                sways[0] + (sways[1] - sways[0]) * 2.0 * part
            } else {
                sways[1] + (sways[2] - sways[1]) * (2.0 * part - 1.0)
            };
            let swayed = place + across * sway;
            let place = if area.holds(swayed) { swayed } else { place };
            [place.x, place.y]
        });
        let points: Vec<_> = points.collect();
        let pressure = match pressures {
            [even] => Touch::Even(*even),
            list => Touch::PerPoint(
                (0..count)
                    .map(|index| {
                        let part = index as f64 / (count - 1).max(1) as f64;
                        let at = part * (list.len() - 1) as f64;
                        let before = at.floor() as usize;
                        let after = (before + 1).min(list.len() - 1);
                        list[before] + (list[after] - list[before]) * at.fract()
                    })
                    .collect(),
            ),
        };
        Stroke {
            points,
            pressure,
            circles: None,
            paint: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CANVAS: [f64; 2] = [400.0, 300.0];

    fn fill(directions: Directions, spacing: f64) -> Fill {
        Fill {
            // An L, so that lines meet a corner that points inward.
            area: vec![
                [20.0, 20.0],
                [220.0, 20.0],
                [220.0, 100.0],
                [120.0, 100.0],
                [120.0, 220.0],
                [20.0, 220.0],
            ],
            curved: false,
            directions,
            spacing,
            length: 50.0,
            pressure: Touch::PerPoint(vec![1.0, 0.5]),
            paints: Vec::new(),
            edge: false,
            loose: 0.0,
            clumps: None,
        }
    }

    fn strokes(fill: &Fill, seed: u64) -> Result<Vec<Stroke>, String> {
        fill.strokes(
            |pressure| Reach::even(5.0 * pressure),
            CANVAS,
            "a group",
            seed,
        )
    }

    fn turning() -> Directions {
        let at = |at, angle| Direction { at, angle };
        Directions::AtPlaces(vec![at([20.0, 20.0], 0.0), at([120.0, 220.0], 90.0)])
    }

    #[test]
    fn strokes_cover_an_area_and_stay_inside_it() {
        for directions in [Directions::Even(30.0), turning()] {
            let fill = fill(directions, 6.0);
            let strokes = strokes(&fill, 1).unwrap();
            let area = Area {
                corners: fill.area.iter().map(|&[x, y]| Point::new(x, y)).collect(),
                inset: 4.999 * (1.0 - PAST),
                open: false,
            };
            let points = strokes.iter().flat_map(|stroke| &stroke.points);
            let points: Vec<Point> = points.map(|&[x, y]| Point::new(x, y)).collect();
            assert!(points.iter().all(|&point| area.holds(point)));
            // How much of the area a 10 mm brush reaches.
            let (mut reached, mut all) = (0, 0);
            for (x, y) in (0..50).flat_map(|x| (0..50).map(move |y| (x, y))) {
                let place = Point::new(22.5 + 4.0 * f64::from(x), 22.5 + 4.0 * f64::from(y));
                if !area.holds(place) {
                    continue;
                }
                all += 1;
                let near = strokes.iter().any(|stroke| {
                    stroke.points.windows(2).any(|ends| {
                        let [a, b] = [ends[0], ends[1]].map(|[x, y]| Point::new(x, y));
                        (0..=10).any(|i| a.lerp(b, f64::from(i) / 10.0).distance(place) < 5.0)
                    })
                });
                reached += i32::from(near);
            }
            assert!(all > 1000);
            assert!(
                f64::from(reached) > 0.95 * f64::from(all),
                "{reached} of {all}"
            );
        }
    }

    /// How much of the area a brush that reaches this far gets to, but for its rim.
    fn covered(fill: &Fill, reach: f64) -> f64 {
        let strokes = fill
            .strokes(|_| Reach::even(reach), CANVAS, "a group", 1)
            .unwrap();
        let area = Area {
            corners: fill.area.iter().map(|&[x, y]| Point::new(x, y)).collect(),
            // The brush is round, so it does not get into corners.
            inset: 3.0,
            open: false,
        };
        let (mut reached, mut all) = (0, 0);
        for (x, y) in (-10..110).flat_map(|x| (-10..85).map(move |y| (x, y))) {
            let place = Point::new(4.0 * f64::from(x), 4.0 * f64::from(y));
            if !area.holds(place) {
                continue;
            }
            all += 1;
            let near = strokes.iter().any(|stroke| {
                stroke.points.windows(2).any(|ends| {
                    let [a, b] = [ends[0], ends[1]].map(|[x, y]| Point::new(x, y));
                    (0..=20).any(|i| a.lerp(b, f64::from(i) / 20.0).distance(place) < reach)
                })
            });
            reached += i32::from(near);
        }
        f64::from(reached) / f64::from(all)
    }

    #[test]
    fn long_strokes_of_a_wide_brush_leave_no_gaps_at_the_ends() {
        for angle in [-10.0, -5.0, 0.0, 4.0, 15.0] {
            let fill = Fill {
                area: vec![[-10.0, 62.0], [350.0, 62.0], [350.0, 135.0], [-10.0, 135.0]],
                curved: false,
                directions: Directions::Even(angle),
                spacing: 16.0,
                length: 130.0,
                pressure: Touch::Even(0.9),
                paints: Vec::new(),
                edge: false,
                loose: 0.0,
                clumps: None,
            };
            let covered = covered(&fill, 17.0);
            assert!(covered > 0.92, "{angle}: {covered}");
        }
    }

    #[test]
    fn a_brush_held_on_its_edge_leaves_gaps_and_stays_inside() {
        let fill = fill(Directions::Even(0.0), 6.0);
        let reach = |_| Reach {
            aside: 1.0,
            farthest: 5.0,
        };
        let strokes = fill.strokes(reach, CANVAS, "a group", 1).unwrap();
        assert!(strokes.len() > 20);
        for [x, y] in strokes.iter().flat_map(|stroke| &stroke.points) {
            let inside = |at: f64, to: f64| (24.9..=to - 4.9).contains(&at);
            assert!(inside(*x, 220.0) && inside(*y, 220.0), "{x} {y}");
        }
    }

    #[test]
    fn strokes_go_the_way_asked_and_the_same_way_each_time() {
        let even = fill(Directions::Even(90.0), 12.0);
        let first = strokes(&even, 1).unwrap();
        for stroke in &first {
            let (from, to) = (stroke.points[0], stroke.points[stroke.points.len() - 1]);
            assert!(to[1] - from[1] > 4.0 * (to[0] - from[0]).abs());
            assert!(matches!(&stroke.pressure, Touch::PerPoint(p) if p[0] == 1.0));
        }
        let all = |seed| format!("{:?}", strokes(&even, seed).unwrap());
        assert!(all(1) == all(1) && all(1) != all(2));
    }

    #[test]
    fn an_edge_runs_all_the_way_around_and_each_stroke_takes_one_of_the_paints() {
        let paint = |name: &str| Recipe::from([(name.to_owned(), 1.0)]);
        let mut fill = fill(Directions::Even(30.0), 6.0);
        let plain = strokes(&fill, 1).unwrap();
        assert!(plain.iter().all(|stroke| stroke.paint.is_none()));
        fill.edge = true;
        fill.paints = vec![paint("sea"), paint("sand")];
        let all = strokes(&fill, 1).unwrap();
        let count = |name| {
            let paint = Some(paint(name));
            all.iter().filter(|stroke| stroke.paint == paint).count()
        };
        assert!(count("sea") > all.len() / 4 && count("sand") > all.len() / 4);
        assert_eq!(count("sea") + count("sand"), all.len());
        // Every stroke around it begins where the last ended, and it closes.
        let edge = &all[..all.len() - plain.len()];
        let ends = |stroke: &Stroke| (stroke.points[0], stroke.points[stroke.points.len() - 1]);
        for (index, stroke) in edge.iter().enumerate() {
            let next = &edge[(index + 1) % edge.len()];
            let ([x, y], [to_x, to_y]) = (ends(stroke).1, ends(next).0);
            assert!((x - to_x).hypot(y - to_y) < 1.0, "{index}");
        }
        // 4 x 200 mm around the L, less the corners.
        let long = |stroke: &Stroke| {
            let pairs = stroke.points.windows(2);
            pairs
                .map(|p| (p[0][0] - p[1][0]).hypot(p[0][1] - p[1][1]))
                .sum::<f64>()
        };
        let around: f64 = edge.iter().map(long).sum();
        assert!((740.0..800.0).contains(&around), "{around}");
    }

    #[test]
    fn loose_strokes_stray_but_stay_inside() {
        let mut fill = fill(Directions::Even(90.0), 8.0);
        fill.length = 12.0;
        let spread = |fill: &Fill| {
            let strokes = strokes(fill, 1).unwrap();
            let area = Area {
                corners: fill.area.iter().map(|&[x, y]| Point::new(x, y)).collect(),
                inset: 4.999 * (1.0 - PAST),
                open: false,
            };
            let points = strokes.iter().flat_map(|stroke| &stroke.points);
            assert!(
                points
                    .into_iter()
                    .all(|&[x, y]| area.holds(Point::new(x, y)))
            );
            let angles = strokes.iter().map(|stroke| {
                let (from, to) = (stroke.points[0], stroke.points[stroke.points.len() - 1]);
                (to[0] - from[0])
                    .atan2(to[1] - from[1])
                    .to_degrees()
                    .powi(2)
            });
            (angles.sum::<f64>() / strokes.len() as f64).sqrt()
        };
        let even = spread(&fill);
        fill.loose = 0.8;
        let loose = spread(&fill);
        assert!(loose > 12.0 && loose > 2.0 * even, "{even} {loose}");
    }

    #[test]
    fn clumps_gather_strokes_and_lean_to_a_paint() {
        let paint = |name: &str| Recipe::from([(name.to_owned(), 1.0)]);
        let mut fill = fill(Directions::Even(90.0), 7.0);
        fill.length = 10.0;
        fill.paints = vec![paint("light"), paint("dark")];
        // Mean distance to the nearest other stroke, and how often that has the same paint.
        let near = |fill: &Fill| {
            let strokes = strokes(fill, 1).unwrap();
            let (mut far, mut same) = (0.0, 0.0);
            for (index, stroke) in strokes.iter().enumerate() {
                let others = strokes
                    .iter()
                    .enumerate()
                    .filter(|(other, _)| *other != index);
                let away = |other: &Stroke| middle(other).distance(middle(stroke));
                let (_, next) = others
                    .min_by(|a, b| away(a.1).total_cmp(&away(b.1)))
                    .unwrap();
                far += away(next);
                same += f64::from(u8::from(next.paint == stroke.paint));
            }
            let count = strokes.len() as f64;
            (far / count, same / count)
        };
        let (even, _) = near(&fill);
        fill.clumps = Some(30.0);
        let (gathered, same) = near(&fill);
        assert!(gathered < 0.8 * even, "{even} {gathered}");
        assert!(same > 0.6, "{same}");
    }

    #[test]
    fn leaves_out_what_lies_past_the_border() {
        let mut fill = fill(Directions::Even(0.0), 8.0);
        fill.area = vec![
            [300.0, 200.0],
            [460.0, 200.0],
            [460.0, 360.0],
            [300.0, 360.0],
        ];
        fill.length = 15.0;
        for stroke in strokes(&fill, 1).unwrap() {
            let on = |&[x, y]: &[f64; 2]| x < 405.0 && y < 305.0;
            assert!(stroke.points.iter().any(on), "{:?}", stroke.points);
        }
        fill.area = vec![
            [410.0, 200.0],
            [460.0, 200.0],
            [460.0, 290.0],
            [410.0, 290.0],
        ];
        assert!(strokes(&fill, 1).unwrap_err().contains("off the canvas"));
    }

    #[test]
    fn a_curved_outline_is_round_but_for_corners_given_twice() {
        let mut fill = fill(Directions::Even(0.0), 4.0);
        // Eight places on a circle.
        let on = |turn: f64| {
            let way = Vec2::from_angle(turn * std::f64::consts::TAU);
            [100.0 + 60.0 * way.x, 100.0 + 60.0 * way.y]
        };
        fill.area = (0..8).map(|k| on(f64::from(k) / 8.0)).collect();
        fill.curved = true;
        fill.edge = true;
        let middle = Point::new(100.0, 100.0);
        for place in fill.corners() {
            assert!((place.distance(middle) - 60.0).abs() < 1.5, "{place}");
        }
        // Strokes reach closer to the round edge than the straight sides would let them.
        let farthest = |fill: &Fill| {
            let strokes = strokes(fill, 1).unwrap();
            let points = strokes.iter().flat_map(|stroke| stroke.points.clone());
            let between = points.filter(|&[x, y]| {
                let turn = (y - 100.0).atan2(x - 100.0) / std::f64::consts::TAU * 8.0;
                (turn - turn.round()).abs() > 0.4
            });
            between.fold(0.0_f64, |far, [x, y]| far.max((x - 100.0).hypot(y - 100.0)))
        };
        let round = farthest(&fill);
        fill.curved = false;
        assert!(round > farthest(&fill) + 2.0);

        // A drop: round below and sharp above.
        fill.area = vec![
            [50.0, 20.0],
            [50.0, 20.0],
            [70.0, 80.0],
            [50.0, 100.0],
            [30.0, 80.0],
        ];
        fill.curved = true;
        let corners = fill.corners();
        let turned = |index: usize| {
            let at = |k: usize| corners[(index + k) % corners.len()];
            turns(at(0), at(1), at(2))
        };
        let sharp: Vec<Point> = (0..corners.len())
            .filter(|&index| turned(index))
            .map(|index| corners[(index + 1) % corners.len()])
            .collect();
        assert_eq!(sharp, [Point::new(50.0, 20.0)]);
    }

    #[test]
    fn says_what_is_wrong() {
        let wrong = |change: fn(&mut Fill)| {
            let mut fill = fill(Directions::Even(0.0), 12.0);
            change(&mut fill);
            strokes(&fill, 1).unwrap_err()
        };
        assert!(wrong(|f| f.area.truncate(2)).contains("three corners"));
        assert!(wrong(|f| f.area[0] = [4000.0, 0.0]).starts_with(".area[0]"));
        assert!(wrong(|f| f.spacing = 0.0).starts_with(".spacing"));
        assert!(wrong(|f| f.length = f64::NAN).starts_with(".length"));
        assert!(wrong(|f| f.pressure = Touch::Even(0.0)).starts_with(".pressure"));
        assert!(wrong(|f| f.directions = Directions::AtPlaces(vec![])).contains("one angle"));
        assert!(wrong(|f| f.loose = 2.0).starts_with(".loose"));
        assert!(wrong(|f| f.clumps = Some(5.0)).starts_with(".clumps"));
        assert!(wrong(|f| f.spacing = 1.0).contains("400 is the most"));
        let narrow = wrong(|f| f.area = vec![[10.0, 10.0], [100.0, 10.0], [100.0, 16.0]]);
        assert!(narrow.contains("too narrow"));
    }
}
