//! Runs a painting's marks over a fresh canvas.

use std::f64::consts::PI;

use bottega_score::{Cleaning, Header, Mark, Painting, Step};
use kurbo::{PathEl, Point, Vec2};

use crate::brush::{Brushes, Paint, full_load};
use crate::bundle::{Bundles, identity, taken_up};
use crate::canvas::Canvas;
use crate::config::{Library, Shape, Tool};
use crate::contact::{Footprint, Hold, LANES, Outline, Pose, SECTIONS, farthest, press};
use crate::force::{Load, Press, Scratch, exchange, grip};
use crate::level::level;
use crate::noise::mix;

/// How full a tool is when its hairs begin to skip the valleys, against a full load, for
/// paint that holds its shape. By eye.
const DRY: f64 = 0.4;
/// Paint that bears less than this, in pascals, runs into the valleys of the weave by
/// itself, and the less it bears the less of it that takes. It is the pull of surface
/// tension on a weave 40 µm deep with a thread each 0.7 mm: 0.033 N/m × 40 µm × (2π / 0.7 mm)².
const RUNS: f64 = 100.0;
/// Heights of the valleys and ridges under a tool, against what hairs that barely touch
/// reach, for a guess at how much of the canvas they miss. By eye.
const HEIGHTS: [f64; 5] = [-0.5, -0.2, 0.0, 0.2, 0.5];
/// How many passing hairs it takes at most to cover a place, near enough. By eye, on
/// strokes with little paint.
const OFTEN: f64 = 8.0;
/// How often over the distance a tool carries lifted paint each bundle evens it out
/// with the next. By eye, on an edge between two wet colors gone over eight times.
const MINGLED: f64 = 8.0;
/// Paint that soaks in between hairs 1 m wide, in meters of thickness over the whole
/// contact. Hairs of half the width have twice the surface. By eye.
const SOAKED: f64 = 1.2e-9;
/// How stiff the hair itself is, in pascals. Measured on human hair (`research/brush.md`,
/// 8.10); none was found for the hair of brushes.
const HAIR_MODULUS: f64 = 4.1e9;
/// Share of the cross-section of a tool that is hair. A guess.
const PACKED: f64 = 0.5;
/// How often over the back of the contact the hairs cut their furrows whole. By eye.
const CUT: f64 = 6.0;
/// Share of the paint pushed by the outermost hairs that spills out beside the tool. By
/// eye.
const SPILLS: f64 = 0.22;
/// Distance between presses, as a fraction of half the contact's length. Close
/// enough that the presses do not show.
const PRESS_SPACING: f64 = 0.1;
/// The same for a tool that stirs, whose contact has no edges that could show.
const STIR_SPACING: f64 = 0.2;
/// Relief is measured against the mean height this far around, in meters. The
/// hairs give way to anything broader. By eye, and wider than a groove.
const RELIEF_REACH: f64 = 0.001;
/// Most cells a canvas may have, which keeps a mistyped cell size from taking
/// all memory. About 10 GB of state with six pigments.
const MOST_CELLS: f64 = 1.0e8;

#[derive(Debug, thiserror::Error)]
pub enum PerformError {
    #[error("there is no {kind} named {name}")]
    Unknown { kind: &'static str, name: String },
    #[error("{0} is a pencil and takes no paint")]
    Loaded(String),
    #[error("{0} is round and has no edge to hold at an angle; leave out angle")]
    Edgeless(String),
    #[error("the canvas would need {0:.0} million cells; use a larger cell")]
    TooLarge(f64),
}

/// Columns and rows of cells in a picture.
pub fn grid(header: &Header) -> Result<(usize, usize), PerformError> {
    let [columns, rows] = [header.width, header.height].map(|side| (side / header.cell).round());
    if columns * rows > MOST_CELLS {
        return Err(PerformError::TooLarge(columns * rows / 1.0e6));
    }
    Ok((columns as usize, rows as usize))
}

/// A painting being performed, one mark at a time.
pub struct Performance<'a> {
    library: &'a Library,
    seed: u64,
    marks: u32,
    /// Pigments met so far, in the order of the canvas's planes.
    pigments: Vec<String>,
    canvas: Canvas,
    /// Brushes with numbers, which keep their paint from mark to mark.
    brushes: Brushes,
}

impl<'a> Performance<'a> {
    /// Sets up the bare support.
    pub fn new(header: &Header, library: &'a Library) -> Result<Self, PerformError> {
        let surface = find(&library.surfaces, "surface", &header.support)?;
        let medium = find(&library.media, "medium", &header.medium)?;
        let grid = grid(header)?;
        Ok(Self {
            library,
            seed: header.seed,
            marks: 0,
            pigments: Vec::new(),
            // Without constraints nothing dries (D29).
            canvas: Canvas::new(
                grid,
                header.cell,
                surface,
                medium,
                header.constraints,
                header.seed,
            ),
            brushes: Brushes::default(),
        })
    }

    /// Performs the next mark. Changes nothing if the mark names a tool or
    /// pigment that does not exist.
    pub fn add(&mut self, mark: &Mark) -> Result<(), PerformError> {
        if let Some(pencil) = self.library.pencils.get(&mark.tool) {
            if !mark.pigments.is_empty() {
                return Err(PerformError::Loaded(mark.tool.clone()));
            }
            if mark.angle.is_some() {
                return Err(PerformError::Edgeless(mark.tool.clone()));
            }
            for name in pencil.lead.pigments.keys() {
                find(&self.library.pigments, "pigment", name)?;
            }
            let look = pencil.lead.look(&self.library.pigments);
            self.marks += 1;
            let seed = mix(self.seed, i64::from(self.marks));
            self.canvas.draw(mark, pencil, look, seed);
            return Ok(());
        }
        let tool = find(&self.library.tools, "tool", &mark.tool)?;
        if mark.angle.is_some() && tool.shape == Shape::Round {
            return Err(PerformError::Edgeless(mark.tool.clone()));
        }
        for (name, _) in &mark.pigments {
            find(&self.library.pigments, "pigment", name)?;
        }
        let paint = self.brushes.load(mark, tool);
        let pigments = paint.shares.iter();
        let pigments = pigments
            .map(|(name, share)| (self.plane(name), *share))
            .collect();
        for (name, _) in &paint.lifted {
            self.plane(name);
        }
        let planes = self.pigments.len();
        self.marks += 1;
        let seed = mix(self.seed, i64::from(self.marks));
        let route = Route::new(mark, self.canvas.cell);
        // A brush used again as it is stays as it was held, so that its hairs
        // pass where they passed before, and a stroke back does not turn it over.
        let turn = match paint.turned {
            Some(turned) => turned - route.at(0.0).1.atan2(),
            None => taken_up(seed),
        };
        let bundles = Bundles::new(tool, identity(&mark.tool, mark.brush), seed, turn);
        let mut load = Load {
            volume: bundles.holds.map(|share| share * paint.volume),
            pigments,
            lifted: vec![0.0; SECTIONS * LANES * planes],
            pushed: vec![0.0; LANES * planes],
        };
        for (name, lanes) in &paint.lifted {
            let plane = self.plane(name);
            for (at, part) in load.lifted.chunks_mut(planes).enumerate() {
                part[plane] = lanes[at % LANES] / SECTIONS as f64;
            }
        }
        let dries = dries(tool, self.library.stiffness(&paint.shares));
        let (canvas, number) = (&mut self.canvas, self.marks);
        // Sharing out each press is quicker from one of the threads that share it.
        rayon::scope(|_| {
            perform_mark(
                canvas,
                mark,
                &route,
                (tool, &bundles, dries),
                number,
                seed,
                &mut load,
            );
        });
        let lifted = self.pigments.iter().enumerate().map(|(plane, name)| {
            let lanes = std::array::from_fn(|lane| {
                let parts = (0..SECTIONS).map(|section| section * LANES + lane);
                parts
                    .map(|at| load.lifted[at * planes + plane])
                    .sum::<f64>()
                    + load.pushed[lane * planes + plane]
            });
            (name.clone(), lanes)
        });
        let left = Paint {
            volume: load.volume.iter().sum(),
            shares: paint.shares,
            lifted: lifted
                .filter(|(_, lanes): &(_, [f64; LANES])| lanes.iter().any(|&v| v > 0.0))
                .collect(),
            turned: Some(turn + route.at(route.length).1.atan2()),
        };
        self.brushes.keep(mark, left);
        Ok(())
    }

    /// Cleans brushes. Changes nothing if one is of a kind that does not exist.
    pub fn clean(&mut self, cleaning: &Cleaning) -> Result<(), PerformError> {
        for (tool, _) in &cleaning.brushes {
            find(&self.library.tools, "tool", tool)?;
        }
        self.brushes.clean(cleaning);
        Ok(())
    }

    pub fn brushes(&self) -> &Brushes {
        &self.brushes
    }

    pub fn canvas(&self) -> &Canvas {
        &self.canvas
    }

    /// The canvas plane holding a pigment, added when the pigment is new.
    fn plane(&mut self, name: &str) -> usize {
        if let Some(index) = self.pigments.iter().position(|n| n == name) {
            return index;
        }
        self.pigments.push(name.to_owned());
        self.canvas.add_pigment(&self.library.pigments[name]);
        self.pigments.len() - 1
    }
}

/// Performs a painting from bare support to its last mark.
pub fn perform(painting: &Painting, library: &Library) -> Result<Canvas, PerformError> {
    let mut performance = Performance::new(&painting.header, library)?;
    for step in painting.steps() {
        match step {
            Step::Mark(mark) => performance.add(mark)?,
            Step::Clean(cleaning) => performance.clean(cleaning)?,
        }
    }
    Ok(performance.canvas)
}

fn find<'a, T>(
    from: &'a std::collections::BTreeMap<String, T>,
    kind: &'static str,
    name: &str,
) -> Result<&'a T, PerformError> {
    from.get(name).ok_or_else(|| PerformError::Unknown {
        kind,
        name: name.to_owned(),
    })
}

fn perform_mark(
    canvas: &mut Canvas,
    mark: &Mark,
    route: &Route,
    (tool, bundles, dries): (&Tool, &Bundles, f64),
    number: u32,
    seed: u64,
    load: &mut Load,
) {
    let mut footprint = Footprint::default();
    let mut scratch = Scratch::default();
    let bounds = mark
        .path
        .control_box()
        .inflate(farthest(tool, mark), farthest(tool, mark));
    canvas.measure_relief(bounds, RELIEF_REACH);
    let touches = touches(route, mark, tool, canvas.cell);
    let along = |touch: Option<&Touch>| {
        touch.map_or(0.0, |touch| {
            Outline::new(tool, touch.pressure, &touch.hold).along
        })
    };
    let caps = [along(touches.first()), along(touches.last())];
    let last = touches.len().saturating_sub(1);
    for (index, touch) in touches.into_iter().enumerate() {
        let (at, heading) = route.at(touch.traveled);
        let outline = Outline::new(tool, touch.pressure, &touch.hold);
        let step = touch.distance.min(route.length - touch.traveled);
        let pose = Pose {
            at,
            heading,
            pressure: touch.pressure,
            hold: touch.hold,
            traveled: touch.traveled,
            remaining: route.length - touch.traveled,
            step,
            way: [touch.traveled, touch.traveled + step].map(|at| route.smoothly(at, EVENED)),
            short: (1.0 - route.length / (2.0 * outline.along)).max(0.0),
            drags: route.length > 0.0,
            ends: [index == 0, index == last],
        };
        press(tool, bundles, &pose, canvas.cell, seed, &mut footprint);
        // This touch's part of what a whole pass over the spot does.
        let part_of = |whole: f64| {
            if mark.blends {
                whole * touch.pressure * touch.distance / (2.0 * outline.along)
            } else {
                0.0
            }
        };
        let what = Press {
            yielded: touch.yielded,
            let_go: 1.0 - (-touch.distance / tool.carry_length).exp(),
            lift: part_of(tool.lift),
            now: mark.start as f32,
            hiding_thickness: tool.hiding_thickness,
            stirs: part_of(tool.stirs),
            dries,
            mingled: MINGLED * touch.distance / tool.carry_length,
            soaks: soaks(tool),
            drags: route.length > 0.0,
            pushes: part_of(tool.pushes),
            rides: rides(tool, touch.pressure),
            holds: holds(tool, touch.pressure, outline.narrowest()),
            squeezes: if mark.load > 0.0 {
                (1.0 - tool.edge) * (touch.distance / (2.0 * outline.along)).min(1.0)
            } else {
                0.0
            },
            caps: [-caps[0]..0.0, route.length..route.length + caps[1]],
            last: index == last,
            rounds: pose.short * 2.0 * outline.along / (route.length + 2.0 * outline.along),
            cuts: 1.0 - (-part_of(CUT)).exp(),
            half_width: outline.across,
            // A contact that fades out has no side to heap paint against.
            spills: (1.0 - tool.edge) * SPILLS,
        };
        exchange(
            canvas,
            number,
            load,
            &what,
            bundles,
            &footprint,
            &mut scratch,
        );
    }
    level(canvas, number, bounds, mark.start as f32);
}

/// Lifted paint that soaks into a whole tool before it lets go of it freely, in cubic meters.
pub fn soaks(tool: &Tool) -> f64 {
    SOAKED / tool.hair_width * 0.25 * PI * tool.width * tool.width
}

/// Paint on a tool below which its hairs skip the valleys, in cubic meters, for paint that
/// bears a pull in pascals.
fn dries(tool: &Tool, stiff: f64) -> f64 {
    DRY * full_load(tool) * (stiff / RUNS).min(1.0)
}

/// Paint that stays beneath the tip of a hair, in meters for each pascal that the paint
/// bears.
///
/// The tip is a flat plate, and a plate sinks into stiff paste until (yield stress ×
/// width³) / (2 × force) is left beneath it (`research/furrows-and-side-ridges.md`). A
/// hair bears π²EI / 4L² before it bends away, with I = π × width⁴ / 64. Pressure is
/// the share of that force it is pressed with.
fn rides(tool: &Tool, pressure: f64) -> f64 {
    tool.hair_width.powi(3) / (2.0 * bears(tool) * pressure)
}

/// Force that a hair bears before it bends away, in newtons.
fn bears(tool: &Tool) -> f64 {
    PI.powi(3) * HAIR_MODULUS * tool.hair_width.powi(4)
        / (256.0 * tool.hair_length * tool.hair_length)
}

/// Paint that stays beneath the whole contact of a tool set down, in meters for each
/// pascal that the paint bears.
///
/// A paste between two discs comes to rest when 2 × yield stress × radius / (3 × mean
/// pressure) is left between them: the pull at each face holds the pressure, which falls
/// evenly from the middle to the rim.
fn holds(tool: &Tool, pressure: f64, radius: f64) -> f64 {
    let hair = 0.25 * PI * tool.hair_width * tool.hair_width;
    let mean = PACKED * bears(tool) * pressure / hair;
    2.0 * radius / (3.0 * mean)
}

/// Share of its load that a tool still holds after a mark, near enough: how the
/// brush is turned for it is not known here. `own` is the paint of its own on it, in cubic
/// meters, and the pull in pascals that this can bear.
pub fn left_on_tool(mark: &Mark, tool: &Tool, own: (f64, f64), cell: f64) -> f64 {
    empty(mark, tool, &Route::new(mark, cell), own, cell, |_, _, _| ())
}

/// How thick a loaded brush lays its paint on average across its track: places along
/// the mark from 0 to 1, in order, each with a thickness in meters and the share of the
/// canvas that it reaches. `stiff` is the pull in pascals that the paint can bear.
pub fn laid_along(mark: &Mark, tool: &Tool, stiff: f64, cell: f64) -> Vec<(f64, f64, f64)> {
    let route = Route::new(mark, cell);
    let mut laid = Vec::new();
    let own = (mark.load, stiff);
    empty(mark, tool, &route, own, cell, |touch, given, reached| {
        let across = Outline::new(tool, touch.pressure, &touch.hold).across;
        let covered = 2.0 * across * touch.distance;
        let position = if route.length > 0.0 {
            touch.traveled / route.length
        } else {
            0.0
        };
        laid.push((position, given * mark.load / covered, reached));
    });
    laid
}

/// Empties a brush along a mark. Calls `gives` with each press and the share of the
/// load it gives up, with the share of the canvas beneath it that this reaches. Returns the
/// share left.
fn empty(
    mark: &Mark,
    tool: &Tool,
    route: &Route,
    (volume, stiff): (f64, f64),
    cell: f64,
    mut gives: impl FnMut(&Touch, f64, f64),
) -> f64 {
    let bundles = Bundles::new(tool, identity(&mark.tool, mark.brush), 0, 0.0);
    let dries = dries(tool, stiff);
    let mut left = bundles.holds;
    for touch in touches(route, mark, tool, cell) {
        let (mut given, mut reached) = (0.0, 0.0);
        for (bundle, held) in left.iter_mut().enumerate() {
            let released = 1.0 - (-touch.yielded * bundles.pace[bundle]).exp();
            let whole = dries * bundles.area[bundle];
            let wet = (*held * volume / whole.max(f64::MIN_POSITIVE)).min(1.0);
            let touches = bundles.contact(bundle, 0.5, touch.pressure) * wet;
            let grips = HEIGHTS.map(|high| grip(touches, high));
            let mean = |of: [f64; 5]| of.iter().sum::<f64>() / 5.0;
            let gone = *held * released * mean(grips);
            // Hairs pass a place many times, so paint covers even where few of them reach.
            reached += mean(grips.map(|grip| (OFTEN * grip).min(1.0))) * bundles.area[bundle];
            *held -= gone;
            given += gone;
        }
        gives(&touch, given, reached);
    }
    left.iter().sum()
}

/// One press of the tool.
struct Touch {
    /// Distance from the start of the mark, in meters.
    traveled: f64,
    pressure: f64,
    hold: Hold,
    /// How far the tool drags before the next press, in meters. A dab counts as
    /// far as its contact is long.
    distance: f64,
    /// How much of its paint it gives up, as the exponent of what is left.
    yielded: f64,
}

/// The presses that make a mark, without those where the tool is lifted.
fn touches(route: &Route, mark: &Mark, tool: &Tool, cell: f64) -> Vec<Touch> {
    let length = route.length;
    // How much a tool gives up over a distance. Adds up along a stroke, where
    // the shares it gives up do not.
    let yielded =
        |across: f64, distance: f64| distance * (across / (0.5 * tool.width)) / tool.release_length;
    let mut touches = Vec::new();
    // Distance along the mark, pressure, how the tool is held, and distance dragged.
    let mut contact: Vec<(f64, f64, (Hold, Outline), f64)> = Vec::new();
    let mut next = Some(0.0);
    while let Some(traveled) = next {
        let position = if length > 0.0 { traveled / length } else { 0.0 };
        let pressure = mark.pressure.at(position);
        let hold = Hold::at(
            mark.lean.as_ref(),
            mark.angle.as_ref(),
            position,
            route.at(traveled).1,
        );
        let outline = Outline::new(tool, pressure, &hold);
        let spacing = if tool.stirs > 0.0 {
            STIR_SPACING
        } else {
            PRESS_SPACING
        };
        let step = (spacing * outline.along).max(cell);
        next = Some(traveled + step).filter(|&further| further < length);
        if pressure > 0.0 {
            let distance = if length > 0.0 {
                step.min(length - traveled)
            } else {
                2.0 * outline.along
            };
            contact.push((traveled, pressure, (hold, outline), distance));
        }
        if pressure > 0.0 && next.is_some() {
            continue;
        }
        // The tool has lifted. Touching down gives up paint before any travel,
        // so a contact gives up at least what a dab as firm would.
        let total: f64 = contact
            .iter()
            .map(|(_, _, (_, outline), distance)| yielded(outline.across, *distance))
            .sum();
        let dab = contact
            .iter()
            .map(|(_, _, (_, outline), _)| yielded(outline.across, 2.0 * outline.along))
            .fold(0.0, f64::max);
        let more = if total < dab { dab / total } else { 1.0 };
        touches.extend(
            contact
                .drain(..)
                .map(|(traveled, pressure, (hold, outline), distance)| {
                    let distance = distance * more;
                    Touch {
                        traveled,
                        pressure,
                        hold,
                        distance,
                        yielded: yielded(outline.across, distance),
                    }
                }),
        );
    }
    touches
}

/// Distance to either side over which the way a path goes is evened out, in meters, so that
/// its straight pieces do not show in the ridges beside it.
const EVENED: f64 = 0.0015;

/// A path as straight pieces, measured by distance along it.
pub(crate) struct Route {
    /// Each point, with its distance from the start.
    points: Vec<(f64, Point)>,
    pub(crate) length: f64,
}

impl Route {
    pub(crate) fn new(mark: &Mark, cell: f64) -> Self {
        let mut points: Vec<(f64, Point)> = Vec::new();
        let mut add = |point: Point| match points.last() {
            None => points.push((0.0, point)),
            Some(&(so_far, last)) if last != point => {
                points.push((so_far + last.distance(point), point));
            }
            Some(_) => {}
        };
        let mut first = Point::ZERO;
        kurbo::flatten(&mark.path, 0.1 * cell, |element| match element {
            PathEl::MoveTo(p) => {
                first = p;
                add(p);
            }
            PathEl::LineTo(p) => add(p),
            PathEl::ClosePath => add(first),
            PathEl::QuadTo(..) | PathEl::CurveTo(..) => unreachable!("flattened"),
        });
        let length = points.last().map_or(0.0, |p| p.0);
        Self { points, length }
    }

    /// Position at a distance along the path, and the direction it takes on the whole from
    /// `around` before it to as far after.
    fn smoothly(&self, distance: f64, around: f64) -> (Point, Vec2) {
        let (at, heading) = self.at(distance);
        let [before, after] = [distance - around, distance + around]
            .map(|distance| self.at(distance.clamp(0.0, self.length)).0);
        let way = after - before;
        // One that turns right back has none.
        let way = if way.hypot() > 0.1 * around {
            way.normalize()
        } else {
            heading
        };
        (at, way)
    }

    /// Position and direction at a distance along the path.
    pub(crate) fn at(&self, distance: f64) -> (Point, Vec2) {
        let after = self.points.partition_point(|p| p.0 <= distance);
        let after = after.clamp(1, self.points.len().max(2) - 1);
        let Some(&(d1, p1)) = self.points.get(after) else {
            return (self.points[0].1, Vec2::new(1.0, 0.0));
        };
        let (d0, p0) = self.points[after - 1];
        let heading = (p1 - p0) / (d1 - d0);
        (p0 + heading * (distance - d0), heading)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Kind;

    #[test]
    fn hairs_ride_higher_in_stiff_paint_when_light_or_soft() {
        let mut library = Library::default();
        for (name, text) in [
            ("hog", include_str!("../../../configs/tools/round-hog.toml")),
            (
                "soft",
                include_str!("../../../configs/tools/soft-blender.toml"),
            ),
        ] {
            library.add(Kind::Tool, name, text).unwrap();
        }
        let left = |tool: &str, pressure, bears| rides(&library.tools[tool], pressure) * bears;
        let firm = left("hog", 1.0, 450.0);
        // About a hundredth of an ordinary layer.
        assert!((0.5e-6..3.0e-6).contains(&firm), "{firm}");
        assert!(left("hog", 0.1, 450.0) > 9.0 * firm);
        assert!(left("hog", 1.0, 130.0) < 0.3 * firm);
        assert!(left("soft", 1.0, 450.0) > 3.0 * firm);
    }
}
