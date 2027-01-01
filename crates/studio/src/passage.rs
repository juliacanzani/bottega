//! What a painter sends, and how it becomes marks.
//!
//! Painters work in millimeters and microliters; the file holds meters and
//! cubic meters.

use std::collections::BTreeMap;

use bottega_engine::{Library, Shape, track_width};
use bottega_score::{BezPath, Header, Mark, Pressure, Preview};
use kurbo::{CubicBez, ParamCurveArclen, Point, Rect, Shape as _};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, de::Error};

use crate::kit::Kit;
use crate::mixes::{Mixes, Recipe};

/// Pressure this little above 1 is taken as 1: rounding, and not a mistake.
const SLIP: f64 = 0.01;
/// More paint than a brush could carry, in microliters.
const MOST_LOAD: f64 = 10_000.0;
/// How a stroke of a clean brush without paint is drawn in a preview.
pub const NO_PAINT: [u8; 3] = [0x80; 3];
/// Places along a stroke where its pressure may be set.
const STOPS: f64 = 1.0e4;

/// A passage as the painter writes it.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Sent {
    /// Mixes to name, each with its paints and their parts by volume, such as
    /// {"sky": {"titanium-white": 6, "ultramarine": 1}, "pale-sky": {"sky": 1,
    /// "titanium-white": 1}}. A name then works wherever a pigment's does, here
    /// and in later passages. Mixes in a preview are not kept.
    #[serde(default)]
    pub mixes: BTreeMap<String, Recipe>,
    /// Groups of strokes, painted in order. Later strokes cover earlier ones.
    pub passage: Vec<Item>,
}

#[derive(Debug, JsonSchema)]
#[schemars(untagged)]
pub enum Item {
    Previewed(Previewed),
    New(Group),
}

/// Groups of your last preview, so that you need not write them again.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Previewed {
    /// Their numbers in that preview, counted from 0, such as [0, 1, 3]. Its
    /// mixes come with them, and one you name again takes its new recipe.
    pub previewed: Vec<usize>,
}

impl<'de> Deserialize<'de> for Item {
    /// By hand, since an untagged enum would not say what is wrong.
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(from)?;
        if value.get("previewed").is_some() {
            serde_json::from_value(value).map(Self::Previewed)
        } else {
            serde_json::from_value(value).map(Self::New)
        }
        .map_err(D::Error::custom)
    }
}

/// A passage written out in full.
#[derive(Debug, Clone, Default)]
pub struct Passage {
    pub mixes: BTreeMap<String, Recipe>,
    pub passage: Vec<Group>,
}

impl Sent {
    /// Puts groups of the last preview where the painter names them.
    pub fn in_full(self, last: Option<&Passage>) -> Result<Passage, String> {
        let mut full = Passage::default();
        for (index, item) in self.passage.into_iter().enumerate() {
            let numbers = match item {
                Item::New(group) => {
                    full.passage.push(group);
                    continue;
                }
                Item::Previewed(Previewed { previewed }) => previewed,
            };
            let last = last.ok_or_else(|| {
                format!("passage[{index}].previewed: there has been no preview yet")
            })?;
            for number in numbers {
                let group = last.passage.get(number).ok_or_else(|| {
                    format!(
                        "passage[{index}].previewed: there is no group {number}; the last \
                         preview had {}, counted from 0",
                        last.passage.len()
                    )
                })?;
                full.passage.push(group.clone());
            }
            full.mixes.clone_from(&last.mixes);
        }
        full.mixes.extend(self.mixes);
        Ok(full)
    }
}

/// Strokes made with the same tool and paint.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Group {
    /// The brush, as the studio names it.
    pub tool: String,
    /// Pigments or named mixes and their parts by volume, such as {"ultramarine": 1,
    /// "titanium-white": 3}.
    /// Leave out pigments and load both to stroke with the brush as it is. A
    /// clean one then softens and drags the wet paint beneath it.
    #[serde(default)]
    pub pigments: Recipe,
    /// Paint picked up afresh before each stroke, in microliters.
    #[serde(default)]
    pub load: f64,
    /// Whether the strokes blend with the paint beneath them, as if it were wet,
    /// or cover it, as if it were dry. Only for a studio where paint does not
    /// dry. Strokes cover if you leave it out, and always blend without paint.
    #[serde(default)]
    pub blend: Option<bool>,
    pub strokes: Vec<Stroke>,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Stroke {
    /// [x, y] points the middle of the brush passes through, in millimeters
    /// from the top left corner. A round brush leaves round ends and reaches
    /// half its width past every point on all sides, the ends included: to
    /// stop paint at an edge, stop the points half a width short of it. A flat
    /// brush is always held across its path: it reaches half its width to
    /// either side, and its ends are square and reach only an eighth of its
    /// width past the last point. Points may lie off the canvas, which is how to
    /// cover it to its border, by as much as the canvas is wide or high. The line between them is
    /// smooth; give a point twice for a sharp corner. One point alone is a dab.
    pub points: Vec<[f64; 2]>,
    /// How hard the brush is pressed, from 0 to 1: one number for the whole
    /// stroke, or a list with one for each point.
    /// 0 lifts the brush off; the lightest touch is just above 0, such as 0.01.
    pub pressure: Touch,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(
    untagged,
    expecting = "pressure must be a number, or a list of numbers"
)]
pub enum Touch {
    Even(f64),
    PerPoint(Vec<f64>),
}

/// Said when [`without_empty`] did something.
pub const LEFT_OUT: &str = "\nPaints with 0 parts were left out.";

/// Takes paints with 0 parts out of a recipe, and counts them. One with nothing
/// else in it stays, and is refused later.
pub fn without_empty(recipe: &mut Recipe) -> usize {
    let before = recipe.len();
    if recipe.values().any(|&parts| parts > 0.0) {
        recipe.retain(|_, parts| *parts != 0.0);
    }
    before - recipe.len()
}

impl Touch {
    fn values_mut(&mut self) -> &mut [f64] {
        match self {
            Self::Even(value) => std::slice::from_mut(value),
            Self::PerPoint(values) => values,
        }
    }
}

impl Passage {
    /// Sets right what can only have been meant one way, and says what.
    pub fn tidy(&mut self) -> String {
        let groups = self.passage.iter_mut();
        let recipes = self.mixes.values_mut();
        let mut empty = 0;
        for recipe in recipes.chain(groups.map(|group| &mut group.pigments)) {
            empty += without_empty(recipe);
        }
        let mut pressed = 0;
        let strokes = self.passage.iter_mut().flat_map(|group| &mut group.strokes);
        for pressure in strokes.flat_map(|stroke| stroke.pressure.values_mut()) {
            if *pressure > 1.0 && *pressure <= 1.0 + SLIP {
                *pressure = 1.0;
                pressed += 1;
            }
        }
        let mut said = String::new();
        if empty > 0 {
            said.push_str(LEFT_OUT);
        }
        if pressed > 0 {
            said.push_str("\nPressure just above 1 was taken as 1, the most there is.");
        }
        said
    }

    /// The marks of the passage, all starting at `start`, or what is wrong
    /// with the first stroke that cannot be painted. A kit comes with the tubes
    /// chosen from it.
    pub fn marks(
        &self,
        header: &Header,
        library: &Library,
        mixes: &Mixes,
        kit: Option<(&Kit, &[String])>,
        start: f64,
    ) -> Result<Vec<(Mark, Preview)>, String> {
        let mut marks = Vec::new();
        for (index, group) in self.passage.iter().enumerate() {
            let group_marks = group
                .marks(header, library, mixes, kit, start)
                .map_err(|problem| format!("passage[{index}]{problem}"))?;
            marks.extend(group_marks);
        }
        if marks.is_empty() {
            return Err("the passage holds no strokes".to_owned());
        }
        Ok(marks)
    }
}

impl Group {
    fn marks(
        &self,
        header: &Header,
        library: &Library,
        mixes: &Mixes,
        kit: Option<(&Kit, &[String])>,
        start: f64,
    ) -> Result<Vec<(Mark, Preview)>, String> {
        // Brushes have numbers only in a kit.
        let (name, brush) = match kit {
            Some((kit, _)) => {
                let (name, number) = kit
                    .brush(&self.tool)
                    .map_err(|problem| format!(".tool: {problem}"))?;
                (name, Some(number))
            }
            None => (self.tool.clone(), None),
        };
        let Some(tool) = library.tools.get(&name) else {
            return Err(format!(
                ".tool: there is no tool named {}; there are {}",
                self.tool,
                names(&library.tools)
            ));
        };
        let bare = self.pigments.is_empty() && self.load == 0.0;
        let blends = match self.blend {
            Some(_) if header.constraints => {
                return Err(
                    ".blend: leave it out; here paint blends while it is wet and \
                            covers once what is beneath has dried"
                        .to_owned(),
                );
            }
            Some(false) if bare => {
                return Err(".blend: strokes without paint can only blend".to_owned());
            }
            chosen => chosen.unwrap_or(header.constraints || bare),
        };
        let pigments: Vec<(String, f64)> = if bare {
            Vec::new()
        } else {
            mixes
                .pigments(&self.pigments, library, kit.map(|(_, tubes)| tubes))
                .map_err(|problem| format!(".pigments: {problem}"))?
                .into_iter()
                .collect()
        };
        if !bare && !(self.load > 0.0 && self.load <= MOST_LOAD) {
            return Err(format!(
                ".load: must be above 0 and at most {MOST_LOAD} microliters; to stroke without \
                 fresh paint, leave out pigments and load both"
            ));
        }

        let color = if bare {
            NO_PAINT
        } else {
            library.mixture_color(&pigments)
        };
        self.strokes
            .iter()
            .enumerate()
            .map(|(index, stroke)| {
                let (path, pressure, mean) = stroke
                    .line(header)
                    .map_err(|problem| format!(".strokes[{index}]{problem}"))?;
                // With a used brush it would be a way to wipe it for nothing.
                let canvas = Rect::new(0.0, 0.0, header.width, header.height);
                let reach = path
                    .bounding_box()
                    .inflate(0.5 * tool.width, 0.5 * tool.width);
                if kit.is_some() && !canvas.overlaps(reach) {
                    return Err(format!(
                        ".strokes[{index}]: it lies wholly off the canvas; to get paint off a \
                         brush, clean it"
                    ));
                }
                let mark = Mark {
                    path,
                    tool: name.clone(),
                    brush,
                    pigments: pigments.clone(),
                    load: self.load / 1e9,
                    pressure,
                    blends,
                    start,
                };
                let width = track_width(tool, mean);
                let round = tool.shape == Shape::Round;
                Ok((
                    mark,
                    Preview {
                        color,
                        width,
                        round,
                        bare,
                    },
                ))
            })
            .collect()
    }
}

impl Stroke {
    /// The path in meters, the pressure along it, and the mean pressure.
    fn line(&self, header: &Header) -> Result<(BezPath, Pressure, f64), String> {
        let [width, height] = [header.width, header.height].map(|side| side * 1e3);
        // Far enough for any sweep past the border, and a typo is still caught.
        let reach = |at: f64, side: f64| (-side..=2.0 * side).contains(&at);
        for (index, &[x, y]) in self.points.iter().enumerate() {
            if !reach(x, width) || !reach(y, height) {
                return Err(format!(
                    ".points[{index}]: [{x}, {y}] is too far off the canvas, which is \
                     {width:.0} x {height:.0} mm"
                ));
            }
        }
        let values = match &self.pressure {
            Touch::Even(value) => vec![*value],
            Touch::PerPoint(values) if values.len() == self.points.len() => values.clone(),
            Touch::PerPoint(values) => {
                return Err(format!(
                    ".pressure: {} values for {} points; give one each, or one number for all",
                    values.len(),
                    self.points.len()
                ));
            }
        };
        if values.iter().any(|v| !(0.0..=1.0).contains(v)) {
            return Err(".pressure: must be from 0 to 1".to_owned());
        }
        if values.iter().all(|&v| v == 0.0) {
            return Err(".pressure: 0 lifts the brush off, so this stroke leaves no mark; the lightest touch is just above 0, such as 0.01".to_owned());
        }

        let points: Vec<Point> = self
            .points
            .iter()
            .map(|&[x, y]| Point::new(x / 1e3, y / 1e3))
            .collect();
        let Some(&first) = points.first() else {
            return Err(".points: give at least one".to_owned());
        };
        let segments = through(&points);

        let mut path = BezPath::new();
        path.move_to(first);
        for curve in segments.iter().filter(|c| c.p0 != c.p3) {
            path.curve_to(curve.p1, curve.p2, curve.p3);
        }
        if path.elements().len() == 1 {
            path.line_to(first);
        }

        // Distance along the path at each point, which places its pressure.
        let mut reached = vec![0.0];
        for curve in &segments {
            reached.push(reached[reached.len() - 1] + curve.arclen(1e-6));
        }
        let length = reached[reached.len() - 1];
        let mut stops: Vec<(f64, f64)> = Vec::new();
        for (&distance, &value) in reached.iter().zip(&values) {
            let share = if length > 0.0 { distance / length } else { 0.0 };
            let position = (share * STOPS).round() / STOPS;
            if stops.last().is_none_or(|&(last, _)| position > last) {
                stops.push((position, value));
            }
        }
        let pressure = Pressure::new(stops).ok_or(".pressure: must be from 0 to 1")?;
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        Ok((path, pressure, mean))
    }
}

/// A smooth curve through every point: a centripetal Catmull-Rom spline, which
/// neither loops nor overshoots between close points. One curve per gap.
fn through(points: &[Point]) -> Vec<CubicBez> {
    (1..points.len())
        .map(|index| {
            let (from, to) = (points[index - 1], points[index]);
            let before = index.checked_sub(2).map_or(from, |i| points[i]);
            let after = points.get(index + 1).copied().unwrap_or(to);
            CubicBez::new(from, handle(before, from, to), handle(after, to, from), to)
        })
        .collect()
}

/// The control point beside `at` on the way to `next`, coming from `last`.
fn handle(last: Point, at: Point, next: Point) -> Point {
    let (a, b) = (last.distance(at), at.distance(next));
    if a == 0.0 || b == 0.0 {
        return at;
    }
    let (root_a, root_b) = (a.sqrt(), b.sqrt());
    let weighted = next.to_vec2() * a - last.to_vec2() * b
        + at.to_vec2() * (2.0 * a + 3.0 * root_a * root_b + b);
    (weighted / (3.0 * root_a * (root_a + root_b))).to_point()
}

/// The names in a part of the library, for a message.
pub fn names<T>(of: &BTreeMap<String, T>) -> String {
    of.keys().map(String::as_str).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use kurbo::ParamCurve;

    #[test]
    fn a_line_through_points_is_smooth_and_corners_are_sharp() {
        let at = |x: f64, y: f64| Point::new(x, y);
        let curves = through(&[at(0.0, 0.0), at(3.0, 1.0), at(4.0, 4.0), at(9.0, 4.0)]);
        assert_eq!(curves.len(), 3);
        for pair in curves.windows(2) {
            let (into, out) = (pair[0].p3 - pair[0].p2, pair[1].p1 - pair[1].p0);
            assert!(into.cross(out).abs() < 1e-9 && into.dot(out) > 0.0);
        }

        // Evenly spaced points on a line stay on it.
        let straight = through(&[at(0.0, 0.0), at(1.0, 1.0), at(2.0, 2.0)]);
        let middle = straight[0].eval(0.4);
        assert!((middle.x - middle.y).abs() < 1e-12);

        let corner = through(&[at(0.0, 0.0), at(1.0, 0.0), at(1.0, 0.0), at(1.0, 1.0)]);
        assert_eq!(corner[0].p2, at(1.0, 0.0));
        assert_eq!(corner[2].p1, at(1.0, 0.0));
    }
}
