//! Pictures as a viewer gets them: a part of the canvas, at a limited size.

use bottega_engine::{Area, Canvas, Light, Medium, Picture, RenderError, Renderer};
use schemars::JsonSchema;
use serde::Deserialize;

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
