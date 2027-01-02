//! The preview: strokes drawn flat over the canvas as it is, without performing them.

use std::{collections::BTreeMap, fmt::Write};

use bottega_engine::{
    Brushes, Canvas, Film, Hold, Library, Outline, Pencil, Picture, Shape, Shares, Tool, WORKED,
    contact_length, fade, farthest, laid_along, soaks, to_bytes, track_width,
};
use bottega_score::{Mark, SEE_THROUGH};
use kurbo::{ParamCurve, ParamCurveArclen, ParamCurveDeriv, Point, Vec2};
use resvg::{tiny_skia, usvg};

use crate::kit;

/// Longest piece of a mark drawn at one width, in meters.
const PIECE: f64 = 0.001;
/// A soft brush is pressed down once every so often along its path, as a share of how far it
/// reaches along it.
const STEP: f64 = 0.25;
/// Parts of a soft brush that hold paint of their own, from its back to its front and across.
const PARTS: [usize; 2] = [6, 8];

/// The four parts of a brush nearest a point, and how much each one counts there.
type Parts = [(usize, f32); 4];

/// The canvas in its flat colors, with marks drawn over it in the paints given:
/// where each reaches, without performing it. Paint is as thick as the brush will lay
/// it, so a glaze shows what is beneath. The file's own preview gives a mark
/// one width; this follows the pressure, so the edges are where the paint will
/// land. A soft brush without paint picks up what is still wet beneath it, carries it
/// along and lays it down again, on what is wet and on what is dry, starting with what is
/// in it already. `now` is when the marks start, in seconds on the paint clock.
pub fn flat(
    canvas: &Canvas,
    brushes: &Brushes,
    now: f64,
    marks: &[(Mark, Shares)],
    library: &Library,
    longest: u32,
) -> Result<Picture, String> {
    let mut sheet = Sheet::new(canvas, now, longest);
    // What soft brushes carry from one stroke to the next.
    let carried = brushes.used().map(|(brush, held)| {
        let (mut paint, volume) = (Loose::default(), held.volume() as f32);
        paint.film.add(&library.film(&held.mixed()), volume);
        paint.thick = volume;
        (brush.clone(), paint)
    });
    let mut carried: BTreeMap<(String, u32), Loose> = carried.collect();
    for (mark, paint) in marks {
        if let Some(pencil) = library.pencils.get(&mark.tool) {
            sheet.pencil(mark, pencil, pencil.lead.color(&library.pigments))?;
            continue;
        }
        let tool = &library.tools[&mark.tool];
        if !mark.pigments.is_empty() {
            sheet.glaze(mark, paint, library, canvas.cell)?;
        } else if tool.stirs > 0.0 {
            let brush = mark.brush.map(|number| (mark.tool.clone(), number));
            let before = brush.as_ref().and_then(|brush| carried.get(brush));
            let after = sheet.stir(mark, tool, before.copied().unwrap_or_default());
            if let Some(brush) = brush {
                carried.insert(brush, after);
            }
        } else {
            sheet.ghost(mark, tool, kit::color(paint, library))?;
        }
    }
    Ok(sheet.picture())
}

/// Paint that can move, mixed through: how it takes in and scatters light, and its thickness
/// in meters or its volume in cubic meters.
#[derive(Clone, Copy, Default)]
struct Loose {
    film: Film,
    thick: f32,
}

impl Loose {
    fn add(&mut self, other: &Self, times: f32) {
        self.film.add(&other.film, times);
        self.thick += other.thick * times;
    }
}

/// A picture being drawn, and the paint on it that can move.
struct Sheet {
    /// Width and height of the canvas, in meters.
    size: [f64; 2],
    /// Pixels to a meter.
    scale: f64,
    columns: usize,
    rows: usize,
    /// Linear red, green and blue.
    colors: Vec<[f32; 3]>,
    /// The paint that a brush can stir up.
    loose: Vec<Loose>,
    /// Linear color of everything beneath it.
    under: Vec<[f32; 3]>,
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
        let mut loose = Vec::with_capacity(columns * rows);
        let mut under = Vec::with_capacity(columns * rows);
        for row in 0..rows {
            for column in 0..columns {
                let mut color = [0.0; 3];
                let mut wet = Loose::default();
                let mut beneath = [0.0; 3];
                let mut count = 0.0;
                for y in cells(row, rows, canvas.rows) {
                    for x in cells(column, columns, canvas.columns) {
                        let index = y * canvas.columns + x;
                        for (sum, band) in color.iter_mut().zip(canvas.color(index)) {
                            *sum += band;
                        }
                        let (film, thick, below) = canvas.loose(index, now);
                        wet.add(&Loose { film, thick }, 1.0);
                        for (sum, band) in beneath.iter_mut().zip(below) {
                            *sum += band;
                        }
                        count += 1.0;
                    }
                }
                colors.push(color.map(|sum| sum / count));
                let mut mean = Loose::default();
                mean.add(&wet, 1.0 / count);
                loose.push(mean);
                under.push(beneath.map(|sum| sum / count));
            }
        }
        Self {
            size,
            scale,
            columns,
            rows,
            colors,
            loose,
            under,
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
        let laid = laid_along(mark, tool, library.stiffness(paint), cell);
        let thickest = laid.iter().map(|&(_, thick, _)| thick).fold(0.0, f64::max);
        if thickest <= 0.0 {
            return Ok(());
        }
        // Drawn in colors that stand for its thickness and for the share of the canvas it reaches.
        let gray = |position: f64, _| {
            let next = laid.partition_point(|&(at, ..)| at <= position);
            let (_, thick, reached) = laid[next.saturating_sub(1)];
            [thick / thickest, reached, 0.0].map(|share| (share * 255.0).round() as u8)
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
            |covered, [thick, reached, _], color, loose, under| {
                let thick = f32::from(thick) / 255.0 * thickest as f32;
                let reached = f32::from(reached) / 255.0;
                if reached <= 0.0 {
                    return;
                }
                // A brush short of paint leaves some of the canvas bare.
                let over = film.over(thick / reached, *color);
                blend(color, over, covered * reached);
                // What lies too deep beneath it can no longer be stirred up.
                let thick = thick * covered;
                let buried = (thick / WORKED).min(1.0);
                let mut deep = Film::default();
                deep.add(&loose.film, buried);
                *under = deep.over(1.0, *under);
                let mut all = Loose::default();
                all.add(loose, 1.0 - buried);
                all.film.add(&film, thick);
                all.thick += thick;
                *loose = all;
            },
        )
    }

    /// Draws a line of a pencil, as dark as it will be without the tooth of the paper.
    fn pencil(&mut self, mark: &Mark, pencil: &Pencil, lead: [f32; 3]) -> Result<(), String> {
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
            |covered, [gray, ..], color, _, _| {
                let covers = f64::from(gray) / 255.0;
                blend(color, Pencil::shade(covers, lead, *color), covered);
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
            |covered, drawn, color, _, _| {
                blend(color, drawn.map(linear), covered * SEE_THROUGH as f32);
            },
        )
    }

    /// Calls `change` for each pixel that shapes of a mark cover, no farther from it than
    /// `width`, with how much of it they cover, the color they have there, and the pixel's
    /// own color, loose paint and what is beneath that.
    fn each(
        &mut self,
        mark: &Mark,
        width: f64,
        shapes: &str,
        mut change: impl FnMut(f32, [u8; 3], &mut [f32; 3], &mut Loose, &mut [f32; 3]),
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
                        &mut self.loose[index],
                        &mut self.under[index],
                    );
                }
            }
        }
        Ok(())
    }

    /// Works the paint that can move with a soft brush, much as the engine does but more
    /// coarsely: in each part of the brush the hairs pick some up and let go of some of what
    /// they picked up before. Takes the paint already in the brush, and returns what is in
    /// it afterward.
    fn stir(&mut self, mark: &Mark, tool: &Tool, before: Loose) -> Loose {
        let [back, lanes] = PARTS;
        let area = 1.0 / (self.scale * self.scale);
        let length: f64 = mark.path.segments().map(|s| s.arclen(1e-6)).sum();
        let mut held = vec![Loose::default(); back * lanes];
        let mut before = Some(before);
        // The share of a pixel's first color that is left, for each that was worked.
        let mut worked: BTreeMap<usize, (f32, [f32; 3])> = BTreeMap::new();
        let least = STEP * contact_length(tool, mark.pressure.at(0.5)) / 2.0;
        let places = steps(mark, least.max(1.0 / self.scale));
        let apart = length / places.len().max(1) as f64;
        let mut cells: Vec<(usize, Parts, f32)> = Vec::new();
        for (place, along, position) in places {
            let pressure = mark.pressure.at(position);
            if pressure <= 0.0 {
                continue;
            }
            let hold = Hold::at(mark.lean.as_ref(), mark.angle.as_ref(), position, along);
            let outline = Outline::new(tool, pressure, &hold);
            let (far, wide) = (outline.along, outline.across);
            let moved = if length > 0.0 { apart } else { 2.0 * far };
            let strength = tool.stirs * pressure * moved / (2.0 * far);
            let let_go = 1.0 - (-moved / tool.carry_length).exp();

            let middle = place.to_vec2() * self.scale;
            let reach = far.max(wide) * self.scale;
            let span =
                |middle: f64| (middle - reach).floor() as i64..=(middle + reach).ceil() as i64;
            let mut shares = vec![0.0_f32; held.len()];
            cells.clear();
            for row in span(middle.y) {
                for column in span(middle.x) {
                    let at = Vec2::new(column as f64 + 0.5, row as f64 + 0.5) - middle;
                    let at = at / self.scale;
                    let (ahead, aside) = (along.dot(at) / far, along.cross(at) / wide);
                    let share = fade(ahead.hypot(aside), tool.edge) as f32;
                    if share <= 0.0 {
                        continue;
                    }
                    // Between the middles of four parts, or the parts would show.
                    let between = |v: f64, count: usize| {
                        let at =
                            (0.5 * (v + 1.0) * count as f64 - 0.5).clamp(0.0, (count - 1) as f64);
                        let first = (at as usize).min(count - 2);
                        (first, (at - first as f64) as f32)
                    };
                    let ((a, over_a), (b, over_b)) = (between(ahead, back), between(aside, lanes));
                    let first = a * lanes + b;
                    let parts = [
                        (first, (1.0 - over_a) * (1.0 - over_b)),
                        (first + 1, (1.0 - over_a) * over_b),
                        (first + lanes, over_a * (1.0 - over_b)),
                        (first + lanes + 1, over_a * over_b),
                    ];
                    for (part, its) in parts {
                        shares[part] += share * its;
                    }
                    let inside = (0..self.columns as i64).contains(&column)
                        && (0..self.rows as i64).contains(&row);
                    if inside {
                        let index = row as usize * self.columns + column as usize;
                        cells.push((index, parts, share));
                    }
                }
            }
            // Dry hairs keep what they pick up until they have soaked up enough.
            let whole: f32 = shares.iter().sum();
            if whole <= 0.0 {
                continue;
            }
            if let Some(before) = before.take() {
                // Spread by how firmly each part touches, or its corners would leave specks.
                for (part, share) in held.iter_mut().zip(&shares) {
                    part.add(&before, share / whole);
                }
            }
            let given: Vec<Loose> = held
                .iter_mut()
                .zip(&shares)
                .map(|(held, &share)| {
                    let mut given = Loose::default();
                    if share <= 0.0 || held.thick <= 0.0 {
                        return given;
                    }
                    let soaks = soaks(tool) * f64::from(share / whole);
                    let carried = f64::from(held.thick);
                    let gone = (let_go * carried / (carried + soaks)) as f32;
                    given.add(held, gone / share / area as f32);
                    let mut left = Loose::default();
                    left.add(held, 1.0 - gone);
                    *held = left;
                    given
                })
                .collect();
            for &(index, parts, share) in &cells {
                let taken = 1.0 - (-strength as f32 * share).exp();
                let loose = &mut self.loose[index];
                let mut laid = Loose::default();
                for (part, its) in parts {
                    laid.add(&given[part], share * its);
                }
                if loose.thick <= 0.0 && laid.thick <= 0.0 {
                    continue;
                }
                let (left, _) = worked
                    .entry(index)
                    .or_insert_with(|| (1.0, loose.film.over(1.0, self.under[index])));
                *left *= 1.0 - taken;
                for (part, its) in parts {
                    held[part].add(loose, taken * area as f32 * its);
                }
                let mut now = Loose::default();
                now.add(loose, 1.0 - taken);
                now.add(&laid, 1.0);
                *loose = now;
            }
        }
        for (index, (left, before)) in worked {
            let now = self.loose[index].film.over(1.0, self.under[index]);
            for ((color, before), now) in self.colors[index].iter_mut().zip(before).zip(now) {
                // Paint laid over other paint, or beside it in the pixel, looks unlike the
                // two mixed until the brush has mixed them.
                *color = (now + (*color - before) * left).clamp(0.0, 1.0);
            }
        }
        let mut after = before.unwrap_or_default();
        held.iter().for_each(|part| after.add(part, 1.0));
        after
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
