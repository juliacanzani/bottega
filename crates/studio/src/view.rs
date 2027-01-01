//! Pictures as a viewer gets them: a part of the canvas, at a limited size.

use bottega_engine::{Area, Canvas, Light, Medium, Picture, RenderError, Renderer};
use resvg::{tiny_skia, usvg};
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

/// The flat picture a plain SVG viewer would show of a painting file.
pub fn flat(text: &str, longest: u32) -> Result<Picture, String> {
    let tree = usvg::Tree::from_str(text, &usvg::Options::default(), &usvg::Resolvers::default())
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
