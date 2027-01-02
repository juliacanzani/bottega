//! The preview: strokes drawn flat over the canvas as it is, without performing them.

use std::{collections::BTreeMap, fmt::Write};

use bottega_engine::{
    Canvas, Hold, Library, Outline, Pencil, Picture, Shape, Shares, Tool, contact_length, farthest,
    laid_along, to_bytes, track_width,
};
use bottega_score::{Mark, SEE_THROUGH};
use kurbo::{ParamCurve, ParamCurveArclen, ParamCurveDeriv, Point, Vec2};
use resvg::{tiny_skia, usvg};

use crate::kit;

/// Longest piece of a mark drawn at one width, in meters.
const PIECE: f64 = 0.001;
/// A soft brush blurs once every so often along its path, as a share of its width.
const STEP: f64 = 0.25;
/// How far one blur reaches, as a share of how far the brush carries paint.
/// Fitted with `SHARE` to bands of wet paint blended along, across and in circles.
const SPREAD: f64 = 2.0;
/// Share of the blurred color a blur leaves at the middle of the brush.
const SHARE: f32 = 0.3;
/// How far a clean soft brush travels over wet paint to fill, as a share of its width.
/// This and the next two are fitted to the three soft brushes dragged from wet paint
/// onto dry, at four pressures.
const FILLS: f64 = 0.75;
/// How far it travels over dry paint until about a third is left, against how far
/// it carries paint.
const EMPTIES: f64 = 15.0;
/// How thickly a full brush lays on dry paint what it picked up, at full pressure,
/// per square root of a meter of its width. At 1 it hides about two thirds.
const DRAGS: f64 = 45.0;

/// The canvas in its flat colors, with marks drawn over it in the paints given:
/// where each reaches, without performing it. Paint is as thick as the brush will lay
/// it, so a glaze shows what is beneath. The file's own preview gives a mark
/// one width; this follows the pressure, so the edges are where the paint will
/// land. A soft brush without paint blurs what is still wet beneath it, along its
/// path, and drags it onto what is dry. `now` is when the marks start, in seconds
/// on the paint clock.
pub fn flat(
    canvas: &Canvas,
    now: f64,
    marks: &[(Mark, Shares)],
    library: &Library,
    longest: u32,
) -> Result<Picture, String> {
    let mut sheet = Sheet::new(canvas, now, longest);
    for (mark, paint) in marks {
        if let Some(pencil) = library.pencils.get(&mark.tool) {
            sheet.pencil(mark, pencil)?;
            continue;
        }
        let tool = &library.tools[&mark.tool];
        if !mark.pigments.is_empty() {
            sheet.glaze(mark, paint, library, canvas.cell)?;
        } else if tool.stirs > 0.0 {
            let dragged = sheet.drag(mark, tool);
            sheet.blur(mark, tool);
            sheet.lay(dragged);
        } else {
            sheet.ghost(mark, tool, kit::color(paint, library))?;
        }
    }
    Ok(sheet.picture())
}

/// A picture being drawn, and how wet it is.
struct Sheet {
    /// Width and height of the canvas, in meters.
    size: [f64; 2],
    /// Pixels to a meter.
    scale: f64,
    columns: usize,
    rows: usize,
    /// Linear red, green and blue.
    colors: Vec<[f32; 3]>,
    /// From 0, dry or bare, to 1.
    wet: Vec<f32>,
}

impl Sheet {
    /// The canvas as it is, each pixel the mean of the cells in it.
    fn new(canvas: &Canvas, now: f64, longest: u32) -> Self {
        let size = [canvas.columns, canvas.rows].map(|cells| cells as f64 * canvas.cell);
        let scale = f64::from(longest) / size[0].max(size[1]);
        let [columns, rows] = size.map(|side| (side * scale).round().max(1.0) as usize);
        let cells = |pixel: usize, pixels: usize, cells: usize| {
            let from = pixel * cells / pixels;
            from..((pixel + 1) * cells / pixels).max(from + 1)
        };
        let mut colors = Vec::with_capacity(columns * rows);
        let mut wet = Vec::with_capacity(columns * rows);
        for row in 0..rows {
            for column in 0..columns {
                let mut color = [0.0; 3];
                let mut wetness = 0.0;
                let mut count = 0.0;
                for y in cells(row, rows, canvas.rows) {
                    for x in cells(column, columns, canvas.columns) {
                        let index = y * canvas.columns + x;
                        for (sum, band) in color.iter_mut().zip(canvas.color(index)) {
                            *sum += band;
                        }
                        wetness += canvas.wetness(index, now).unwrap_or(0.0);
                        count += 1.0;
                    }
                }
                colors.push(color.map(|sum| sum / count));
                wet.push(wetness / count);
            }
        }
        Self {
            size,
            scale,
            columns,
            rows,
            colors,
            wet,
        }
    }

    /// Lays a mark's paint over the picture, as thick as the brush will lay it.
    fn glaze(
        &mut self,
        mark: &Mark,
        paint: &Shares,
        library: &Library,
        cell: f64,
    ) -> Result<(), String> {
        let tool = &library.tools[&mark.tool];
        let film = library.film(paint);
        let laid = laid_along(mark, tool, cell);
        let thickest = laid.iter().map(|&(_, thick)| thick).fold(0.0, f64::max);
        if thickest <= 0.0 {
            return Ok(());
        }
        // Drawn in grays that stand for its thickness.
        let gray = |position: f64, _| {
            let next = laid.partition_point(|&(at, _)| at <= position);
            let (_, thick) = laid[next.saturating_sub(1)];
            [(thick / thickest * 255.0).round() as u8; 3]
        };
        let shapes = draw(
            mark,
            |position, along| tip(mark, tool, position, along),
            gray,
        );
        self.each(
            mark,
            widest(mark, tool),
            &shapes,
            |covered, [gray, ..], color, wet| {
                let thick = f32::from(gray) / 255.0 * thickest as f32;
                let over = film.over(thick, *color);
                blend(color, over, covered);
                if covered >= 0.5 {
                    *wet = 1.0;
                }
            },
        )
    }

    /// Draws a line of a pencil, as dark as it will be without the tooth of the paper.
    fn pencil(&mut self, mark: &Mark, pencil: &Pencil) -> Result<(), String> {
        let touches =
            |position, along| pencil.touches(&Hold::at(mark.lean.as_ref(), None, position, along));
        let tip = |position, along| match mark.lean {
            Some(_) => Tip::Held(touches(position, along).places(along)),
            None => Tip::Round(pencil.point),
        };
        // Drawn in grays that stand for the share covered.
        let gray = |position: f64, along| {
            let covers = pencil.covers(mark.pressure.at(position), &touches(position, along));
            [(covers * 255.0).round() as u8; 3]
        };
        let shapes = draw(mark, tip, gray);
        self.each(
            mark,
            pencil.point.max(pencil.side()),
            &shapes,
            |covered, [gray, ..], color, _| {
                let covers = f64::from(gray) / 255.0;
                blend(color, pencil.shade(covers, *color), covered);
            },
        )
    }

    /// Draws a mark that lays no paint, see-through as a whole.
    fn ghost(&mut self, mark: &Mark, tool: &Tool, shown: [u8; 3]) -> Result<(), String> {
        let shapes = draw(
            mark,
            |position, along| tip(mark, tool, position, along),
            |_, _| shown,
        );
        self.each(
            mark,
            widest(mark, tool),
            &shapes,
            |covered, drawn, color, _| {
                blend(color, drawn.map(linear), covered * SEE_THROUGH as f32);
            },
        )
    }

    /// Calls `change` for each pixel that shapes of a mark cover, no farther from it than
    /// `width`, with how much of it they cover, the color they have there, and the pixel's own color and wetness.
    fn each(
        &mut self,
        mark: &Mark,
        width: f64,
        shapes: &str,
        mut change: impl FnMut(f32, [u8; 3], &mut [f32; 3], &mut f32),
    ) -> Result<(), String> {
        // Only the part of the picture that the mark can reach.
        let reach = mark.path.control_box().inflate(width, width);
        let span = |from: f64, to: f64, end: usize| {
            let from = ((from * self.scale).floor().max(0.0) as usize).min(end);
            from..((to * self.scale).ceil().max(0.0) as usize).min(end)
        };
        let columns = span(reach.x0, reach.x1, self.columns);
        let rows = span(reach.y0, reach.y1, self.rows);
        if shapes.is_empty() || columns.is_empty() || rows.is_empty() {
            return Ok(());
        }
        let [wide, high] = self.size;
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {wide} {high}\">{shapes}</svg>"
        );
        let tree =
            usvg::Tree::from_str(&svg, &usvg::Options::default(), &usvg::Resolvers::default())
                .map_err(|e| e.to_string())?;
        let mut pixels = tiny_skia::Pixmap::new(columns.len() as u32, rows.len() as u32)
            .ok_or("the picture has no size")?;
        let scale = self.scale as f32 * wide as f32 / tree.size().width();
        let transform = tiny_skia::Transform::from_scale(scale, scale)
            .post_translate(-(columns.start as f32), -(rows.start as f32));
        resvg::render(&tree, transform, &mut pixels.as_mut());
        for (row, line) in rows.zip(pixels.pixels().chunks(columns.len())) {
            for (column, over) in columns.clone().zip(line) {
                if over.alpha() > 0 {
                    let covered = f32::from(over.alpha()) / 255.0;
                    let over = over.demultiply();
                    let index = row * self.columns + column;
                    change(
                        covered,
                        [over.red(), over.green(), over.blue()],
                        &mut self.colors[index],
                        &mut self.wet[index],
                    );
                }
            }
        }
        Ok(())
    }

    /// Blurs the wet paint under a mark, a little at a time and along its path,
    /// so that going over a place again blurs it more.
    fn blur(&mut self, mark: &Mark, tool: &Tool) {
        let reach = SPREAD * tool.carry_length * self.scale;
        for (place, along, position) in steps(mark, STEP * tool.width) {
            let radius = 0.5 * width(mark, tool, position, along) * self.scale;
            self.blur_once(place, along, radius, reach);
        }
    }

    /// Blurs a round patch along a direction. Lengths are in pixels.
    fn blur_once(&mut self, place: Point, along: Vec2, radius: f64, reach: f64) {
        let middle = place.to_vec2() * self.scale;
        let span = |middle: f64, end: usize| {
            let from = (middle - radius).floor().max(0.0) as usize;
            from..((middle + radius).ceil().max(0.0) as usize).min(end)
        };
        let weights: [(f64, f32); 9] = std::array::from_fn(|index| {
            let away = (index as f64 - 4.0) / 2.0;
            (away * reach, (-0.5 * away * away).exp() as f32)
        });
        let mut blurred = Vec::new();
        for row in span(middle.y, self.rows) {
            for column in span(middle.x, self.columns) {
                let index = row * self.columns + column;
                let at = Vec2::new(column as f64 + 0.5, row as f64 + 0.5);
                let share = 1.0 - (at - middle).hypot2() / (radius * radius);
                if share <= 0.0 || self.wet[index] <= 0.0 {
                    continue;
                }
                let mut sum = [0.0; 3];
                let mut total = 0.0;
                for (away, weight) in weights {
                    let from = at + along * away;
                    if from.x < 0.0 || from.y < 0.0 {
                        continue;
                    }
                    let (column, row) = (from.x as usize, from.y as usize);
                    if column >= self.columns || row >= self.rows {
                        continue;
                    }
                    let from = row * self.columns + column;
                    let weight = weight * self.wet[from];
                    total += weight;
                    for (sum, color) in sum.iter_mut().zip(self.colors[from]) {
                        *sum += weight * mixing(color);
                    }
                }
                let share = SHARE * share as f32 * self.wet[index];
                let mut color = self.colors[index];
                for (color, sum) in color.iter_mut().zip(sum) {
                    let own = mixing(*color);
                    *color = mixed(own + (sum / total - own) * share);
                }
                blurred.push((index, color));
            }
        }
        for (index, color) in blurred {
            self.colors[index] = color;
        }
    }

    /// What a soft brush picks up from wet paint along a mark and lays on dry paint:
    /// for each pixel it reaches, how much of it is hidden and by what, in the terms
    /// of `mixing`.
    fn drag(&self, mark: &Mark, tool: &Tool) -> BTreeMap<usize, (f32, [f32; 3])> {
        let mut dragged = BTreeMap::new();
        let middle = (0.5 * tool.width * self.scale).ceil() as i32;
        // The brush in lanes a pixel wide, each with how full it is and of what color.
        let mut lanes = vec![(0.0_f64, [0.0_f32; 3]); 2 * middle as usize + 1];
        let step = 1.0 / self.scale;
        let fills = 1.0 - (-step / (FILLS * tool.width)).exp();
        let empties = 1.0 - (-step / (EMPTIES * tool.carry_length)).exp();
        for (place, along, position) in steps(mark, step) {
            let pressure = mark.pressure.at(position);
            let radius = 0.5 * width(mark, tool, position, along) * self.scale;
            let thick = DRAGS * (tool.width * pressure).sqrt();
            let across = Vec2::new(-along.y, along.x);
            for (lane, (full, held)) in (-middle..).zip(&mut lanes) {
                let away = f64::from(lane);
                let at = place.to_vec2() * self.scale + across * away;
                let inside = (0.0..self.columns as f64).contains(&at.x)
                    && (0.0..self.rows as f64).contains(&at.y);
                if away.abs() >= radius || !inside {
                    continue;
                }
                let index = at.y as usize * self.columns + at.x as usize;
                let wet = f64::from(self.wet[index]);
                let taken = fills * wet;
                if taken > 0.0 {
                    let new = (taken / (*full + taken)) as f32;
                    for (held, color) in held.iter_mut().zip(self.colors[index]) {
                        *held += (mixing(color) - *held) * new;
                    }
                }
                *full += (1.0 - *full) * taken;
                let middling = (1.0 - (away / radius).powi(2)).powi(2);
                let hides = (1.0 - wet) * (1.0 - (-thick * middling * *full).exp());
                *full -= *full * empties * (1.0 - wet);
                let (most, color) = dragged.entry(index).or_insert((0.0, *held));
                if hides as f32 > *most {
                    (*most, *color) = (hides as f32, *held);
                }
            }
        }
        dragged
    }

    /// Lays what a brush dragged. It is thin but wet.
    fn lay(&mut self, dragged: BTreeMap<usize, (f32, [f32; 3])>) {
        for (index, (hides, held)) in dragged {
            blend(&mut self.colors[index], held.map(mixed), hides);
            self.wet[index] = self.wet[index].max(hides);
        }
    }

    fn picture(&self) -> Picture {
        let bytes = |color: &[f32; 3]| {
            let [r, g, b] = to_bytes(*color);
            [r, g, b, 255]
        };
        Picture {
            width: self.columns as u32,
            height: self.rows as u32,
            rgba: self.colors.iter().flat_map(bytes).collect(),
        }
    }
}

/// Places along a mark no further apart than `step` meters, each with its
/// direction and its position from 0 to 1.
pub fn steps(mark: &Mark, step: f64) -> Vec<(Point, Vec2, f64)> {
    let lengths: Vec<f64> = mark.path.segments().map(|s| s.arclen(1e-6)).collect();
    let length: f64 = lengths.iter().sum();
    let count = (length / step).ceil().max(1.0) as usize;
    let mut segments = mark.path.segments().zip(lengths);
    let Some((mut segment, mut long)) = segments.next() else {
        return Vec::new();
    };
    let mut before = 0.0;
    (0..count)
        .map(|index| {
            let position = (index as f64 + 0.5) / count as f64;
            let at = position * length;
            while at > before + long {
                let Some(next) = segments.next() else { break };
                before += long;
                (segment, long) = next;
            }
            let t = segment.inv_arclen((at - before).clamp(0.0, long), 1e-6);
            let slope = segment.to_cubic().deriv().eval(t).to_vec2();
            let along = if slope.hypot() > 1e-9 {
                slope.normalize()
            } else {
                Vec2::new(1.0, 0.0)
            };
            (segment.eval(t), along, position)
        })
        .collect()
}

/// How strongly thick paint of a color absorbs light against how it scatters it,
/// by Kubelka and Munk. This is what averages when paints are mixed, so yellow
/// and blue make green.
fn mixing(light: f32) -> f32 {
    let light = light.clamp(1e-3, 1.0);
    (1.0 - light) * (1.0 - light) / (2.0 * light)
}

/// The color with that much absorption.
fn mixed(amount: f32) -> f32 {
    1.0 + amount - (amount * amount + 2.0 * amount).sqrt()
}

fn linear(byte: u8) -> f32 {
    let v = f32::from(byte) / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn blend(color: &mut [f32; 3], over: [f32; 3], share: f32) {
    for (color, over) in color.iter_mut().zip(over) {
        *color += (over - *color) * share;
    }
}

/// The outline of a tool that is drawn along a mark.
enum Tip {
    /// Round, of a width.
    Round(f64),
    /// Square across the path, of a width, and how far it reaches along the path.
    Square(f64, f64),
    /// Places around it, from its middle.
    Held(Vec<Vec2>),
}

/// The outline of a brush at a position of a mark that goes some way there.
fn tip(mark: &Mark, tool: &Tool, position: f64, along: Vec2) -> Tip {
    let pressure = mark.pressure.at(position);
    match held(mark, tool, position, along) {
        Some(outline) => Tip::Held(outline.places(along)),
        None => match tool.shape {
            Shape::Round => Tip::Round(track_width(tool, pressure)),
            Shape::Flat => Tip::Square(
                track_width(tool, pressure),
                0.5 * contact_length(tool, pressure),
            ),
        },
    }
}

/// The outline of a brush that is not held upright and across its path.
fn held(mark: &Mark, tool: &Tool, position: f64, along: Vec2) -> Option<Outline> {
    if mark.lean.is_none() && mark.angle.is_none() {
        return None;
    }
    let hold = Hold::at(mark.lean.as_ref(), mark.angle.as_ref(), position, along);
    Some(Outline::new(tool, mark.pressure.at(position), &hold))
}

/// How wide a brush sweeps at a position of a mark that goes some way there.
fn width(mark: &Mark, tool: &Tool, position: f64, along: Vec2) -> f64 {
    held(mark, tool, position, along).map_or_else(
        || track_width(tool, mark.pressure.at(position)),
        |outline| 2.0 * outline.across,
    )
}

/// As far as a brush can reach from a mark, and a little more.
fn widest(mark: &Mark, tool: &Tool) -> f64 {
    tool.width.max(farthest(tool, mark))
}

/// The smallest outline without hollows around places, in order around it.
fn around(mut places: Vec<Point>) -> Vec<Point> {
    places.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let half = |places: &mut dyn Iterator<Item = Point>| {
        let mut kept: Vec<Point> = Vec::new();
        for place in places {
            while let [.., a, b] = kept[..]
                && (b - a).cross(place - b) <= 0.0
            {
                kept.pop();
            }
            kept.push(place);
        }
        // The other half begins with it.
        kept.pop();
        kept
    };
    let mut outline = half(&mut places.iter().copied());
    outline.extend(half(&mut places.iter().rev().copied()));
    outline
}

/// Draws a mark as short pieces, each the outline the tool sweeps there. `tip` is given
/// a place from 0 to 1 along the mark and the way it goes there. `color` is given such
/// places too.
fn draw(
    mark: &Mark,
    tip: impl Fn(f64, Vec2) -> Tip,
    color: impl Fn(f64, Vec2) -> [u8; 3],
) -> String {
    let mut svg = String::new();
    let length: f64 = mark.path.segments().map(|s| s.arclen(1e-6)).sum();
    let mut traveled = 0.0;
    for segment in mark.path.segments() {
        let long = segment.arclen(1e-6);
        let pieces = (long / PIECE).ceil().max(1.0) as u32;
        for piece in 0..pieces {
            let [from, middle, to] =
                [0.0, 0.5, 1.0].map(|part| (f64::from(piece) + part) / f64::from(pieces));
            let position = if length > 0.0 {
                (traveled + middle * long) / length
            } else {
                0.0
            };
            if mark.pressure.at(position) <= 0.0 {
                continue;
            }
            let (a, z) = (segment.eval(from), segment.eval(to));
            let along = if a == z {
                Vec2::new(1.0, 0.0)
            } else {
                (z - a).normalize()
            };
            let [r, g, b] = color(position, along);
            let color = format!("#{r:02x}{g:02x}{b:02x}");
            let mut line = |a: Point, z: Point, width: f64, cap: &str| {
                write!(
                    svg,
                    "<path d=\"M{} {} L{} {}\" stroke=\"{color}\" stroke-width=\"{width}\" \
                     stroke-linecap=\"{cap}\"/>",
                    a.x, a.y, z.x, z.y
                )
            };
            match tip(position, along) {
                Tip::Round(width) => line(a, z, width, "round"),
                Tip::Square(width, reach) => {
                    line(a - along * reach, z + along * reach, width, "butt")
                }
                Tip::Held(places) => {
                    let swept = places.iter().flat_map(|&place| [a + place, z + place]);
                    let corners: Vec<String> = around(swept.collect())
                        .iter()
                        .map(|place| format!("{} {}", place.x, place.y))
                        .collect();
                    let corners = corners.join(" L");
                    write!(svg, "<path d=\"M{corners} Z\" fill=\"{color}\"/>")
                }
            }
            .expect("writing to a string does not fail");
        }
        traveled += long;
    }
    svg
}
