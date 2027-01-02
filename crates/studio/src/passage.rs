//! What a painter sends, and how it becomes marks.
//!
//! Painters work in millimeters and microliters; the file holds meters and
//! cubic meters.

use std::collections::BTreeMap;

use bottega_engine::{Hold, Library, Outline, Pencil, Shape, Tool, to_bytes, track_width};
use bottega_score::{Angle, BezPath, Header, Lean, MOST_TILT, Mark, Pressure, Preview};
use kurbo::{CubicBez, ParamCurve, ParamCurveArclen, Point, Rect, Shape as _, Vec2};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, de::Error};

use crate::fill::{Fill, Reach};
use crate::flat::steps;
use crate::kit::{Kit, pencils};
use crate::mixes::{Mixes, Recipe};

/// Pressure this little above 1 is taken as 1: rounding, and not a mistake.
const SLIP: f64 = 0.01;
/// More paint than a brush could carry, in microliters.
const MOST_LOAD: f64 = 10_000.0;
/// How a stroke of a clean brush without paint is drawn in a preview.
pub const NO_PAINT: [u8; 3] = [0x80; 3];
/// How far each circle along a line lies past the last, as a share of the
/// brush's width. By eye, on two bands blended at a quarter, a half and three
/// quarters, which came out blotchy.
const APART: f64 = 0.25;
/// Smallest circle, in millimeters. Smaller ones could not be told from a line.
const LEAST_CIRCLE: f64 = 1.0;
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
    New(Box<Group>),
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
                    full.passage.push(*group);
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
    /// The brush or pencil, as the studio names it.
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
    /// How far the handle leans from upright, in degrees from 0 to 80. Give it together
    /// with lean, or leave both out to hold the tool upright. Of a brush leaned well over, from about
    /// 45, the hairs lie on their side: the touch grows longer the way the handle leans, and
    /// narrower across that.
    #[serde(default)]
    pub tilt: Option<f64>,
    /// Which way the handle leans, in degrees on the canvas: 0 right, 90 down, 180 left, -90
    /// up. It stays so however the strokes turn. Leaning the way a stroke goes pulls
    /// the hairs along smoothly; against it pushes them and is rougher.
    #[serde(default)]
    pub lean: Option<f64>,
    /// Only for a flat brush: the way its edge lies, in degrees on the canvas. 0 is level and
    /// 90 upright. It stays so however the strokes turn, so a stroke along the edge is thin
    /// and one across it broad. Without it the edge stays across the path.
    #[serde(default)]
    pub angle: Option<f64>,
    /// True to draw the strokes along a ruler. Without it lines wander a little, as a
    /// hand does.
    #[serde(default)]
    pub ruled: bool,
    /// The strokes, in order. Give these or a fill, and not both.
    #[serde(default)]
    pub strokes: Vec<Stroke>,
    /// In place of strokes: an area for the studio to fill with them.
    #[serde(default)]
    pub fill: Option<Fill>,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Stroke {
    /// [x, y] points the middle of the brush passes through, in millimeters
    /// from the top left corner. A round brush leaves round ends and reaches
    /// half its width past every point on all sides, the ends included: to
    /// stop paint at an edge, stop the points half a width short of it. A flat
    /// brush is held across its path unless the group gives an angle: it reaches half its width to
    /// either side, and its ends are square and reach only an eighth of its
    /// width past the last point. Points may lie off the canvas, which is how to
    /// cover it to its border, by as much as the canvas is wide or high. The line between them is
    /// smooth; give a point twice for a sharp corner. One point alone is a dab.
    pub points: Vec<[f64; 2]>,
    /// How hard the brush is pressed, from 0 to 1: one number for the whole
    /// stroke, or a list with one for each point.
    /// 0 lifts the brush off; the lightest touch is just above 0, such as 0.01.
    pub pressure: Touch,
    /// Leave it out for an ordinary stroke. With it the brush goes along the
    /// line in small overlapping circles this wide, in millimeters, which is how
    /// to blend an edge. The studio draws the circles, so give only the line. They
    /// reach as far past its ends as a stroke would, and to either side by half a
    /// circle more.
    #[serde(default)]
    pub circles: Option<f64>,
    /// Paint of its own, which a fill may give it.
    #[serde(skip)]
    #[schemars(skip)]
    pub paint: Option<Recipe>,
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
        let painted = groups.flat_map(|group| {
            let paints = group.fill.iter_mut().flat_map(|fill| &mut fill.paints);
            std::iter::once(&mut group.pigments).chain(paints)
        });
        for recipe in recipes.chain(painted) {
            empty += without_empty(recipe);
        }
        let mut pressed = 0;
        let touches = self.passage.iter_mut().flat_map(|group| {
            let strokes = group.strokes.iter_mut().map(|stroke| &mut stroke.pressure);
            strokes.chain(group.fill.iter_mut().map(|fill| &mut fill.pressure))
        });
        for pressure in touches.flat_map(Touch::values_mut) {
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

    /// The passage with every fill turned into strokes, or what is wrong with the
    /// first one that cannot be.
    pub fn filled(
        &self,
        header: &Header,
        library: &Library,
        kit: Option<&Kit>,
    ) -> Result<Self, String> {
        let mut passage = self.clone();
        for (index, group) in passage.passage.iter_mut().enumerate() {
            let name = group.chance();
            let Some(fill) = group.fill.take() else {
                if group.strokes.is_empty() {
                    return Err(format!("passage[{index}]: give it strokes or a fill"));
                }
                continue;
            };
            if !group.strokes.is_empty() {
                return Err(format!(
                    "passage[{index}]: give it strokes or a fill, not both; put them in two groups"
                ));
            }
            if !fill.paints.is_empty() && !group.pigments.is_empty() {
                return Err(format!(
                    "passage[{index}]: give it pigments or its fill paints, not both"
                ));
            }
            let canvas = [header.width, header.height].map(|side| side * 1e3);
            let strokes = |reach: &dyn Fn(f64) -> Reach| {
                fill.strokes(reach, canvas, &name, header.seed)
                    .map_err(|problem| format!("passage[{index}].fill{problem}"))
            };
            let pencil = find_pencil(&group.tool, header, library, kit)
                .map_err(|problem| format!("passage[{index}].tool: {problem}"))?;
            if let Some(pencil) = pencil {
                let held = group
                    .held(None)
                    .map_err(|problem| format!("passage[{index}]{problem}"))?;
                let ways = fill.directions.angles();
                group.strokes = strokes(&|_| held.reach(|hold| pencil.touches(hold), &ways))?;
                continue;
            }
            let kind = kit.map_or(Ok(group.tool.clone()), |kit| {
                kit.brush(&group.tool).map(|(kind, _)| kind)
            });
            let kind = kind.map_err(|problem| format!("passage[{index}].tool: {problem}"))?;
            let tool = library.tools.get(&kind).ok_or_else(|| {
                format!(
                    "passage[{index}].tool: there is no tool named {}",
                    group.tool
                )
            })?;
            let held = group
                .held(Some(tool))
                .map_err(|problem| format!("passage[{index}]{problem}"))?;
            let ways = fill.directions.angles();
            group.strokes = strokes(&|pressure| {
                if held.upright() {
                    Reach::even(0.5e3 * track_width(tool, pressure))
                } else {
                    held.reach(|hold| Outline::new(tool, pressure, hold), &ways)
                }
            })?;
        }
        Ok(passage)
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

/// How a brush is held for the strokes of a group.
struct Held {
    lean: Option<Lean>,
    angle: Option<Angle>,
}

impl Held {
    fn upright(&self) -> bool {
        self.lean.is_none() && self.angle.is_none()
    }

    /// How far a tool reaches in strokes that go these ways, in degrees, by its outline
    /// for a way of holding it.
    fn reach(&self, outline: impl Fn(&Hold) -> Outline, ways: &[f64]) -> Reach {
        let mut reach = Reach::even(0.0);
        for way in ways {
            let heading = Vec2::from_angle(way.to_radians());
            let hold = Hold::at(self.lean.as_ref(), self.angle.as_ref(), 0.0, heading);
            let outline = outline(&hold);
            reach.aside = reach.aside.max(1e3 * outline.across);
            for place in outline.places(heading) {
                reach.farthest = reach.farthest.max(1e3 * place.hypot());
            }
        }
        reach
    }
}

/// Width of the track a mark leaves, in meters, on average where its brush is held.
fn mean_width(mark: &Mark, tool: &Tool, pressure: f64) -> f64 {
    if mark.lean.is_none() && mark.angle.is_none() {
        return track_width(tool, pressure);
    }
    let steps = steps(mark, 0.5 * tool.width);
    let count = steps.len().max(1) as f64;
    let widths = steps.into_iter().map(|(_, heading, position)| {
        let hold = Hold::at(mark.lean.as_ref(), mark.angle.as_ref(), position, heading);
        2.0 * Outline::new(tool, pressure, &hold).across
    });
    widths.sum::<f64>() / count
}

/// How much of its track a pencil covers, and the width of that track in meters, on average
/// along a mark.
fn mean_track(mark: &Mark, pencil: &Pencil, pressure: f64) -> (f64, f64) {
    let steps = steps(mark, pencil.point);
    let (mut covers, mut width) = (0.0, 0.0);
    for (_, heading, position) in &steps {
        let hold = Hold::at(mark.lean.as_ref(), None, *position, *heading);
        let touches = pencil.touches(&hold);
        covers += pencil.covers(pressure, &touches);
        width += 2.0 * touches.across;
    }
    let count = steps.len().max(1) as f64;
    (covers / count, width / count)
}

impl Group {
    /// How the painter holds the brush, or the pencil if there is none, or what is wrong
    /// with it.
    fn held(&self, tool: Option<&Tool>) -> Result<Held, String> {
        let lean = match (self.tilt, self.lean) {
            (None, None) => None,
            (Some(tilt), Some(lean)) => {
                if !(0.0..=MOST_TILT).contains(&tilt) {
                    return Err(format!(
                        ".tilt: must be from 0, upright, to {MOST_TILT} degrees"
                    ));
                }
                let toward = around("lean", lean)?;
                Lean::new(vec![(0.0, tilt)], toward)
            }
            _ => {
                return Err(
                    ": tilt says how far the handle leans and lean which way; give both or neither"
                        .to_owned(),
                );
            }
        };
        let angle = match self.angle {
            Some(_) if tool.is_none() => {
                return Err(".angle: leave it out; a pencil has no edge to turn".to_owned());
            }
            Some(_) if tool.is_some_and(|tool| tool.shape == Shape::Round) => {
                return Err(
                    ".angle: leave it out; a round brush has no edge to turn, and only a flat \
                     one does"
                        .to_owned(),
                );
            }
            Some(angle) => Some(around("angle", angle)?),
            None => None,
        };
        Ok(Held { lean, angle })
    }

    fn marks(
        &self,
        header: &Header,
        library: &Library,
        mixes: &Mixes,
        kit: Option<(&Kit, &[String])>,
        start: f64,
    ) -> Result<Vec<(Mark, Preview)>, String> {
        let pencil = find_pencil(&self.tool, header, library, kit.map(|(kit, _)| kit))
            .map_err(|problem| format!(".tool: {problem}"))?;
        if let Some(pencil) = pencil {
            return self.drawn(header, library, pencil, start);
        }
        if self.ruled {
            return Err(".ruled: leave it out; only a pencil goes along a ruler".to_owned());
        }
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
        let held = self.held(Some(tool))?;
        let own = self.strokes.iter().any(|stroke| stroke.paint.is_some());
        let bare = self.pigments.is_empty() && !own && self.load == 0.0;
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
        let worked_out = |recipe: &Recipe| -> Result<Vec<(String, f64)>, String> {
            let pigments = mixes.pigments(recipe, library, kit.map(|(_, tubes)| tubes))?;
            Ok(pigments.into_iter().collect())
        };
        let pigments = if bare || self.strokes.iter().all(|stroke| stroke.paint.is_some()) {
            Vec::new()
        } else {
            worked_out(&self.pigments).map_err(|problem| format!(".pigments: {problem}"))?
        };
        if !bare && !(self.load > 0.0 && self.load <= MOST_LOAD) {
            return Err(format!(
                ".load: must be above 0 and at most {MOST_LOAD} microliters; to stroke without \
                 fresh paint, leave out pigments and load both"
            ));
        }

        self.strokes
            .iter()
            .enumerate()
            .map(|(index, stroke)| {
                let (path, pressure, mean) = stroke
                    .line(header, tool.width)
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
                let pigments = match &stroke.paint {
                    Some(paint) => {
                        worked_out(paint).map_err(|problem| format!(".fill.paints: {problem}"))?
                    }
                    None => pigments.clone(),
                };
                let color = if bare {
                    NO_PAINT
                } else {
                    library.mixture_color(&pigments)
                };
                let mark = Mark {
                    path,
                    tool: name.clone(),
                    brush,
                    pigments,
                    load: self.load / 1e9,
                    pressure,
                    blends,
                    lean: held.lean.clone(),
                    angle: held.angle.clone(),
                    ruled: false,
                    start,
                };
                let width = mean_width(&mark, tool, mean);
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

    /// What a fill's chance goes by: what the painter wrote of the group. The fields are
    /// named one by one, since a field more would move the strokes of every fill.
    fn chance(&self) -> String {
        let Self {
            tool,
            pigments,
            load,
            blend,
            tilt: _,
            lean: _,
            angle: _,
            ruled: _,
            strokes,
            fill,
        } = self;
        format!(
            "Group {{ tool: {tool:?}, pigments: {pigments:?}, load: {load:?}, blend: {blend:?}, \
             strokes: {strokes:?}, fill: {} }}",
            match fill {
                Some(fill) => format!("Some({})", fill.chance()),
                None => "None".to_owned(),
            }
        )
    }

    /// The marks of a pencil.
    fn drawn(
        &self,
        header: &Header,
        library: &Library,
        pencil: &Pencil,
        start: f64,
    ) -> Result<Vec<(Mark, Preview)>, String> {
        let painted = self.strokes.iter().any(|stroke| stroke.paint.is_some());
        if painted || !self.pigments.is_empty() || self.load != 0.0 || self.blend.is_some() {
            return Err(
                ": a pencil takes no paint; leave out pigments, paints, load and blend".to_owned(),
            );
        }
        let held = self.held(None)?;
        let paper = library.surfaces[&header.support].color.linear;
        let lead = pencil.lead.color(&library.pigments);
        let strokes = self.strokes.iter().enumerate();
        strokes
            .map(|(index, stroke)| {
                let (path, pressure, mean) = stroke
                    .line(header, pencil.point)
                    .map_err(|problem| format!(".strokes[{index}]{problem}"))?;
                let mark = Mark {
                    path,
                    tool: self.tool.clone(),
                    brush: None,
                    pigments: Vec::new(),
                    load: 0.0,
                    pressure,
                    blends: false,
                    lean: held.lean.clone(),
                    angle: None,
                    ruled: self.ruled,
                    start,
                };
                let (covers, width) = mean_track(&mark, pencil, mean);
                let preview = Preview {
                    color: to_bytes(Pencil::shade(covers, lead, paper)),
                    width,
                    round: true,
                    bare: false,
                };
                Ok((mark, preview))
            })
            .collect()
    }
}

/// A direction on the canvas that a field gives for a whole stroke.
fn around(field: &str, degrees: f64) -> Result<Angle, String> {
    Some(degrees)
        .filter(|degrees| degrees.abs() <= 360.0)
        .and_then(|degrees| Angle::new(vec![(0.0, degrees)]))
        .ok_or_else(|| format!(".{field}: must be from -360 to 360 degrees"))
}

/// The pencil of a name, or None where there are brushes and no pencils.
fn find_pencil<'a>(
    name: &str,
    header: &Header,
    library: &'a Library,
    kit: Option<&Kit>,
) -> Result<Option<&'a Pencil>, String> {
    let pencils = pencils(kit, library, &header.medium);
    if pencils.is_empty() {
        Ok(None)
    } else if pencils.contains(&name) {
        Ok(library.pencils.get(name))
    } else {
        let pencils = pencils.join(", ");
        Err(format!(
            "there is no pencil named {name}; you have {pencils}"
        ))
    }
}

impl Stroke {
    /// The path in meters, the pressure along it, and the mean pressure, for a
    /// brush of a width in meters.
    fn line(&self, header: &Header, brush: f64) -> Result<(BezPath, Pressure, f64), String> {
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
        let most = width.min(height);
        if let Some(wide) = self.circles
            && !(LEAST_CIRCLE..=most).contains(&wide)
        {
            return Err(format!(
                ".circles: must be from {LEAST_CIRCLE} to {most:.0} mm, or left out for an \
                 ordinary stroke"
            ));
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
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let mut pressure = Pressure::new(stops).ok_or(".pressure: must be from 0 to 1")?;
        if let Some(wide) = self.circles {
            let line = Line {
                segments: &segments,
                reached: &reached,
                start: first,
            };
            (path, pressure) = line.circles(wide / 1e3, APART * brush, &pressure)?;
        }
        Ok((path, pressure, mean))
    }
}

/// The line a stroke follows, in meters.
struct Line<'a> {
    segments: &'a [CubicBez],
    /// Distance along it at the start of each segment, and at the end.
    reached: &'a [f64],
    start: Point,
}

impl Line<'_> {
    /// The place at a distance along it.
    fn at(&self, distance: f64) -> Point {
        let index = self.reached[1..].partition_point(|&end| end < distance);
        match self.segments.get(index).or(self.segments.last()) {
            Some(curve) if curve.p0 != curve.p3 => {
                let along = distance - self.reached[index.min(self.segments.len() - 1)];
                curve.eval(curve.inv_arclen(along.clamp(0.0, curve.arclen(1e-6)), 1e-6))
            }
            Some(curve) => curve.p0,
            None => self.start,
        }
    }

    /// One path that goes along it in circles `wide` across, their middles
    /// about `apart`, and the line's pressure spread along that path.
    fn circles(
        &self,
        wide: f64,
        apart: f64,
        pressure: &Pressure,
    ) -> Result<(BezPath, Pressure), String> {
        let radius = 0.5 * wide;
        let length = self.reached[self.reached.len() - 1];
        // A circle reaches furthest back three quarters of a turn in, and
        // furthest on a quarter in. The middles start and stop where those two
        // just reach the ends of the line.
        let spare = length - wide;
        let (turns, way) = if spare > 0.0 {
            let turns = (spare / apart + 1.5).ceil();
            (turns, (spare / (turns - 1.5) * turns).min(length))
        } else {
            (1.0, 0.0)
        };
        let from = 0.5 * (length - way);
        let quarters = 4 * turns as usize;
        let place = |quarter: usize| {
            self.at(from + way * quarter as f64 / quarters as f64) + radius * turned(quarter)
        };
        // Handles that make four curves a circle, and the line's own advance.
        let handle = radius * 4.0 / 3.0 * (std::f64::consts::PI / 8.0).tan();
        let mut path = BezPath::new();
        path.move_to(place(0));
        for quarter in 0..quarters {
            let (a, b) = (place(quarter), place(quarter + 1));
            let around = radius * (turned(quarter + 1) - turned(quarter));
            let advance = (b - a - around) / 3.0;
            path.curve_to(
                a + handle * turned(quarter + 1) + advance,
                b + handle * turned(quarter) - advance,
                b,
            );
        }
        let stops = (0..=quarters).step_by(4).map(|quarter| {
            let share = quarter as f64 / quarters as f64;
            let position = if length > 0.0 {
                (from + way * share) / length
            } else {
                0.0
            };
            ((share * STOPS).round() / STOPS, pressure.at(position))
        });
        // A stop that changes nothing would only make the file longer.
        let stops: Vec<(f64, f64)> = stops.collect();
        let even = stops.iter().all(|&(_, value)| value == stops[0].1);
        let stops = if even { vec![stops[0]] } else { stops };
        let pressure = Pressure::new(stops).ok_or(".circles: too many along one line")?;
        Ok((path, pressure))
    }
}

/// The direction from the middle of a circle after so many quarter turns.
fn turned(quarter: usize) -> Vec2 {
    [
        Vec2::new(0.0, -1.0),
        Vec2::new(1.0, 0.0),
        Vec2::new(0.0, 1.0),
        Vec2::new(-1.0, 0.0),
    ][quarter % 4]
}

/// A smooth curve through every point: a centripetal Catmull-Rom spline, which
/// neither loops nor overshoots between close points. One curve per gap.
pub(crate) fn through(points: &[Point]) -> Vec<CubicBez> {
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

    #[test]
    fn a_fill_keeps_its_strokes_when_groups_gain_fields() {
        let group = |fields: bool| -> Group {
            let hold = fields.then_some(30.0);
            serde_json::from_value(serde_json::json!({
                "tool": "hb", "ruled": fields, "strokes": [],
                "tilt": hold, "lean": hold, "angle": hold,
            }))
            .unwrap()
        };
        let chance = "Group { tool: \"hb\", pigments: {}, load: 0.0, blend: None, strokes: [], \
                      fill: None }";
        assert_eq!(group(false).chance(), chance);
        assert_eq!(group(true).chance(), chance);
    }

    #[test]
    fn circles_go_along_a_line_and_stay_between_its_ends() {
        let header = Header {
            engine: String::new(),
            performer: bottega_score::MATERIAL.to_owned(),
            support: String::new(),
            medium: String::new(),
            seed: 0,
            constraints: true,
            width: 0.4,
            height: 0.3,
            cell: 1e-3,
        };
        let circled = |points: Vec<[f64; 2]>, pressure: Touch, circles: f64| {
            let stroke = Stroke {
                points,
                pressure,
                circles: Some(circles),
                paint: None,
            };
            stroke.line(&header, 0.018)
        };
        let near = |a: f64, b: f64| (a - b).abs() < 1e-4;

        let ends = Touch::PerPoint(vec![0.2, 1.0]);
        let (path, pressure, _) = circled(vec![[20.0, 100.0], [110.0, 100.0]], ends, 14.0).unwrap();
        let bounds = path.bounding_box();
        assert!(
            near(bounds.y0, 0.093) && near(bounds.y1, 0.107),
            "{bounds:?}"
        );
        assert!(
            (bounds.x0 - 0.02).abs() < 3e-4 && (bounds.x1 - 0.11).abs() < 3e-4,
            "{bounds:?}"
        );
        // 4.5 mm apart or a little less.
        assert_eq!(path.segments().count(), 4 * 19);
        assert!(pressure.at(0.0) < 0.3 && pressure.at(1.0) > 0.9);

        // A dab becomes one circle about its point, and so does a line too short
        // for two.
        for points in [vec![[50.0, 50.0]], vec![[48.0, 50.0], [52.0, 50.0]]] {
            let (path, pressure, _) = circled(points, Touch::Even(0.8), 20.0).unwrap();
            let bounds = path.bounding_box();
            assert!(near(bounds.x0, 0.04) && near(bounds.x1, 0.06), "{bounds:?}");
            assert!(near(bounds.y0, 0.04) && near(bounds.y1, 0.06), "{bounds:?}");
            assert_eq!(pressure.at(0.5), 0.8);
        }

        for odd in [0.0, -5.0, 1000.0, f64::NAN] {
            let refused = circled(vec![[50.0, 50.0]], Touch::Even(1.0), odd);
            assert!(refused.unwrap_err().starts_with(".circles"));
        }
    }
}
