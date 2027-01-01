//! Pictures as a viewer gets them: a part of the canvas, at a limited size.

use std::fmt::Write;

use bottega_engine::{
    Area, Brushes, Canvas, Library, Light, Medium, Picture, RenderError, Renderer, Shape,
    contact_length, track_width,
};
use bottega_score::{Header, Mark, Painting, SEE_THROUGH};
use kurbo::{ParamCurve, ParamCurveArclen, Vec2};
use resvg::{tiny_skia, usvg};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::kit::tinted;

/// Part of the canvas, in millimeters from the top left corner.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Region {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl Region {
    /// The cells it covers, or None if it lies off the canvas.
    pub fn area(self, canvas: &Canvas) -> Option<Area> {
        let meters = [self.left, self.top, self.width, self.height].map(|v| v / 1e3);
        Area::covering(meters, canvas.cell, (canvas.columns, canvas.rows))
    }
}

/// The performed picture under a light: a part of it if `area` is given, with
/// neither side longer than `longest` pixels if that is.
pub fn look(
    renderer: &Renderer,
    canvas: &Canvas,
    medium: &Medium,
    light: &Light,
    area: Option<Area>,
    longest: Option<u32>,
) -> Result<Picture, RenderError> {
    let whole = pollster::block_on(renderer.render(canvas, medium, light))?;
    let part = match area {
        Some(area) => whole.crop(area),
        None => whole,
    };
    Ok(match longest {
        Some(longest) => part.fit(longest),
        None => part,
    })
}

/// Longest piece of a mark drawn at one width, in meters.
const PIECE: f64 = 0.001;

/// The painting as flat shapes: where each mark reaches and its color, without
/// performing it. The file's own preview gives a mark one width; this follows
/// the pressure, so the edges are where the paint will land.
pub fn flat(painting: &Painting, library: &Library, longest: u32) -> Result<Picture, String> {
    let Header { width, height, .. } = painting.header;
    let [r, g, b] = library.surfaces[&painting.header.support].color.srgb;
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {height}\">\
         <rect width=\"{width}\" height=\"{height}\" fill=\"#{r:02x}{g:02x}{b:02x}\"/>"
    );
    let Painting {
        marks, cleanings, ..
    } = painting;
    let cell = painting.header.cell;
    let colors = tinted(&mut Brushes::default(), marks, cleanings, library, cell);
    for (mark, color) in marks.iter().zip(colors) {
        draw(&mut svg, mark, color, library);
    }
    svg.push_str("</svg>");

    let tree = usvg::Tree::from_str(&svg, &usvg::Options::default(), &usvg::Resolvers::default())
        .map_err(|e| e.to_string())?;
    let size = tree.size();
    let scale = longest as f32 / size.width().max(size.height());
    let [width, height] = [size.width(), size.height()].map(|v| (v * scale).round() as u32);
    let mut pixels = tiny_skia::Pixmap::new(width, height).ok_or("the picture has no size")?;
    let transform = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixels.as_mut());
    Ok(Picture {
        width,
        height,
        rgba: pixels.take(),
    })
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

/// How a mix looks.
pub struct Swatch {
    pub thick: [u8; 3],
    pub over_light: [u8; 3],
    pub over_dark: [u8; 3],
}

/// Swatches in a row.
pub const ACROSS: usize = 4;
/// Side of a swatch and the gap around it, in pixels.
const SIDE: usize = 180;
const GAP: usize = 12;

/// Mixes side by side on a neutral gray: thick above, thin below.
pub fn swatches(swatches: &[Swatch]) -> Picture {
    let across = swatches.len().min(ACROSS);
    let down = swatches.len().div_ceil(ACROSS);
    let [width, height] = [across, down].map(|count| count * (SIDE + GAP) + GAP);
    let mut rgba = Vec::with_capacity(4 * width * height);
    for y in 0..height {
        for x in 0..width {
            let place = |at: usize| (at / (SIDE + GAP), (at % (SIDE + GAP)).checked_sub(GAP));
            let ((column, x), (row, y)) = (place(x), place(y));
            let color = match (x, y, swatches.get(row * ACROSS + column)) {
                (Some(_), Some(y), Some(swatch)) if y < SIDE / 2 => swatch.thick,
                (Some(x), Some(_), Some(swatch)) if x < SIDE / 2 => swatch.over_light,
                (Some(_), Some(_), Some(swatch)) => swatch.over_dark,
                _ => [0x77; 3],
            };
            rgba.extend(color);
            rgba.push(255);
        }
    }
    Picture {
        width: width as u32,
        height: height as u32,
        rgba,
    }
}

/// A picture as a PNG file. Pictures are opaque, so it holds no alpha.
pub fn png(picture: &Picture) -> Vec<u8> {
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    let rgb: Vec<u8> = picture
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|pixel| &pixel[..3])
        .copied()
        .collect();
    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(&rgb))
        .expect("writing to memory does not fail");
    file
}
