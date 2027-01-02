//! The preview: a painting drawn flat, without performing it.

use std::fmt::Write;

use bottega_engine::{
    Brushes, Library, Medium, Picture, Shape, Tool, contact_length, to_bytes, track_width,
};
use bottega_score::{Header, Mark, Painting, SEE_THROUGH};
use kurbo::{ParamCurve, ParamCurveArclen, ParamCurveDeriv, Point, Vec2};
use resvg::{tiny_skia, usvg};

use crate::kit::tinted;

/// Longest piece of a mark drawn at one width, in meters.
const PIECE: f64 = 0.001;
/// Marks that start within this many seconds of one another dry as one.
const TOGETHER: f64 = 600.0;
/// How thick paint is taken to be when working out whether it is still wet, in
/// meters. About what a loaded brush leaves.
const THICK: f32 = 6.0e-5;
/// A soft brush blurs once every so often along its path, as a share of its width.
const STEP: f64 = 0.25;
/// How far one blur reaches, as a share of how far the brush carries paint.
/// Fitted with `SHARE` to bands of wet paint blended along, across and in circles.
const SPREAD: f64 = 2.0;
/// Share of the blurred color a blur leaves at the middle of the brush.
const SHARE: f32 = 0.3;

/// The painting as flat shapes: where each mark reaches and its color. The
/// file's own preview gives a mark one width; this follows the pressure, so the
/// edges are where the paint will land. A soft brush without paint blurs what is
/// still wet beneath it, along its path.
pub fn flat(painting: &Painting, library: &Library, longest: u32) -> Result<Picture, String> {
    let Painting {
        header,
        marks,
        cleanings,
    } = painting;
    let drying = header.constraints.then(|| &library.media[&header.medium]);
    let mut sheet = Sheet::new(header, library, longest);
    let colors = tinted(
        &mut Brushes::default(),
        marks,
        cleanings,
        library,
        header.cell,
    );
    let mut shapes = String::new();
    let mut began = 0.0;
    for (mark, color) in marks.iter().zip(colors) {
        let tool = &library.tools[&mark.tool];
        let blurs = tool.stirs > 0.0 && mark.pigments.is_empty();
        if blurs || mark.start > began + TOGETHER {
            sheet.lay(&shapes, began)?;
            shapes.clear();
            began = mark.start;
        }
        if blurs {
            sheet.blur(mark, tool, drying);
        } else {
            draw(&mut shapes, mark, color, library);
        }
    }
    sheet.lay(&shapes, began)?;
    Ok(sheet.picture())
}

/// A picture being drawn, and when its paint was laid.
struct Sheet {
    /// Width and height of the canvas, in meters.
    size: [f64; 2],
    /// Pixels to a meter.
    scale: f64,
    columns: usize,
    rows: usize,
    /// Linear red, green and blue.
    colors: Vec<[f32; 3]>,
    /// On the paint clock, in seconds. None where the canvas is bare.
    laid: Vec<Option<f64>>,
}

impl Sheet {
    fn new(header: &Header, library: &Library, longest: u32) -> Self {
        let size = [header.width, header.height];
        let scale = f64::from(longest) / size[0].max(size[1]);
        let [columns, rows] = size.map(|side| (side * scale).round().max(1.0) as usize);
        let ground = library.surfaces[&header.support].color.srgb.map(linear);
        Self {
            size,
            scale,
            columns,
            rows,
            colors: vec![ground; columns * rows],
            laid: vec![None; columns * rows],
        }
    }

    /// Draws shapes over the picture, as paint laid at one time.
    fn lay(&mut self, shapes: &str, start: f64) -> Result<(), String> {
        if shapes.is_empty() {
            return Ok(());
        }
        let [width, height] = self.size;
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {height}\">{shapes}</svg>"
        );
        let tree =
            usvg::Tree::from_str(&svg, &usvg::Options::default(), &usvg::Resolvers::default())
                .map_err(|e| e.to_string())?;
        let mut pixels = tiny_skia::Pixmap::new(self.columns as u32, self.rows as u32)
            .ok_or("the picture has no size")?;
        let scale = self.scale as f32 * width as f32 / tree.size().width();
        let transform = tiny_skia::Transform::from_scale(scale, scale);
        resvg::render(&tree, transform, &mut pixels.as_mut());
        for ((over, color), laid) in pixels
            .pixels()
            .iter()
            .zip(&mut self.colors)
            .zip(&mut self.laid)
        {
            let covered = f32::from(over.alpha()) / 255.0;
            if covered > 0.0 {
                let over = over.demultiply();
                let over = [over.red(), over.green(), over.blue()].map(linear);
                for (color, over) in color.iter_mut().zip(over) {
                    *color += (over - *color) * covered;
                }
            }
            // A see-through mark lays no paint.
            if covered >= 0.5 {
                *laid = Some(start);
            }
        }
        Ok(())
    }

    /// Blurs the wet paint under a mark, a little at a time and along its path,
    /// so that going over a place again blurs it more.
    fn blur(&mut self, mark: &Mark, tool: &Tool, drying: Option<&Medium>) {
        let wet: Vec<f32> = self
            .laid
            .iter()
            .map(|laid| match (laid, drying) {
                (None, _) => 0.0,
                (Some(_), None) => 1.0,
                (Some(laid), Some(medium)) => medium.wetness((mark.start - laid) as f32, THICK),
            })
            .collect();
        let reach = SPREAD * tool.carry_length * self.scale;
        for (place, along, position) in steps(mark, STEP * tool.width) {
            let radius = 0.5 * track_width(tool, mark.pressure.at(position)) * self.scale;
            self.blur_once(&wet, place, along, radius, reach);
        }
    }

    /// Blurs a round patch along a direction. Lengths are in pixels.
    fn blur_once(&mut self, wet: &[f32], place: Point, along: Vec2, radius: f64, reach: f64) {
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
                if share <= 0.0 || wet[index] <= 0.0 {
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
                    let weight = weight * wet[from];
                    total += weight;
                    for (sum, color) in sum.iter_mut().zip(self.colors[from]) {
                        *sum += weight * mixing(color);
                    }
                }
                let share = SHARE * share as f32 * wet[index];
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
fn steps(mark: &Mark, step: f64) -> Vec<(Point, Vec2, f64)> {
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

/// Draws a mark as short pieces, each the outline the brush sweeps there.
fn draw(svg: &mut String, mark: &Mark, [r, g, b]: [u8; 3], library: &Library) {
    // See-through as a whole, or its pieces would darken one another.
    let bare = mark.pigments.is_empty();
    if bare {
        write!(svg, "<g opacity=\"{SEE_THROUGH}\">").expect("writing to a string does not fail");
    }
    let tool = &library.tools[&mark.tool];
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
            let pressure = mark.pressure.at(position);
            if pressure > 0.0 {
                let (mut a, mut z) = (segment.eval(from), segment.eval(to));
                let width = track_width(tool, pressure);
                let cap = match tool.shape {
                    Shape::Round => "round",
                    Shape::Flat => {
                        let along = if a == z {
                            Vec2::new(1.0, 0.0)
                        } else {
                            (z - a).normalize()
                        } * (0.5 * contact_length(tool, pressure));
                        (a, z) = (a - along, z + along);
                        "butt"
                    }
                };
                write!(
                    svg,
                    "<path d=\"M{} {} L{} {}\" stroke=\"#{r:02x}{g:02x}{b:02x}\" \
                     stroke-width=\"{width}\" stroke-linecap=\"{cap}\"/>",
                    a.x, a.y, z.x, z.y
                )
                .expect("writing to a string does not fail");
            }
        }
        traveled += long;
    }
    if bare {
        svg.push_str("</g>");
    }
}
