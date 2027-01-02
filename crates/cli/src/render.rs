//! Perform a score in the chosen medium, leaving the file untouched.

use std::fs;
use std::io::BufWriter;
use std::path::Path;
use std::time::Instant;

use anyhow::{Context, Result, bail};
use bottega_engine::{Animation, Model, Picture, Renderer, STANDARD_LIGHT, VERSION, grid, perform};
use bottega_score::parse;
use bottega_studio::{Region, look, png};

use crate::{library, make_folder, read, region};

#[derive(clap::Args, Default)]
pub struct View {
    /// Perform the same marks in another medium, such as diffraction, plasma or oil
    #[arg(long)]
    medium: Option<String>,
    /// Name of the light to see oil under [default: standard]
    #[arg(long)]
    light: Option<String>,
    /// Position in the animation loop, from 0 to 1 [default: 0]
    #[arg(long, value_parser = phase)]
    phase: Option<f64>,
    /// Render one four-second animation loop as an animated PNG with this many frames
    #[arg(long, value_parser = clap::value_parser!(u16).range(2..))]
    frames: Option<u16>,
    /// Part of the canvas: left,top,width,height in millimeters
    #[arg(long, value_parser = region)]
    region: Option<Region>,
    /// Shrink the picture so neither side is longer than this many pixels
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
    longest: Option<u32>,
}

fn phase(value: &str) -> Result<f64, String> {
    value
        .parse()
        .ok()
        .filter(|v| (0.0..=1.0).contains(v))
        .ok_or_else(|| "phase must be a number between 0 and 1".to_owned())
}

pub fn render(file: &Path, out: &Path, view: &View, configs: &Path) -> Result<()> {
    let mut painting = parse(&read(file)?).with_context(|| file.display().to_string())?;
    if let Some(name) = &view.medium {
        painting.header.medium.clone_from(name);
    }
    let header = &painting.header;
    // Versions that differ only in the last number give the same picture (D52).
    let minor = |version: &str| version.rsplit_once('.').map(|(minor, _)| minor.to_owned());
    if minor(&header.engine) != minor(VERSION) {
        eprintln!(
            "note: painted with engine {}, performed with {VERSION}; the picture may differ",
            header.engine
        );
    }
    let library = library(configs)?;
    let medium = library.medium(header)?;
    let dimensions = grid(header)?;
    let area = view
        .region
        .map(|region| {
            region
                .on_grid(header.cell, dimensions)
                .context("the region lies off the canvas")
        })
        .transpose()?;
    if out.exists() && file.canonicalize()? == out.canonicalize()? {
        bail!("choose a different output path to keep the score intact");
    }
    let started = Instant::now();
    let (picture, device) = match &medium.model {
        Model::Oil(_) => {
            if view.phase.is_some() || view.frames.is_some() {
                bail!("--phase and --frames require --medium plasma or --medium diffraction");
            }
            let name = view.light.as_deref().unwrap_or(STANDARD_LIGHT);
            let Some(light) = library.lights.get(name) else {
                bail!("there is no light named {name}");
            };
            let canvas = perform(&painting, &library)?;
            let performed = started.elapsed();
            let renderer = pollster::block_on(Renderer::new())?;
            let ready = Instant::now();
            let picture = look(&renderer, &canvas, medium, light, area, view.longest)?;
            let timing = format!(
                "performed in {:.0} ms, lit in {:.0} ms on {}",
                performed.as_secs_f64() * 1e3,
                ready.elapsed().as_secs_f64() * 1e3,
                renderer.device_name,
            );
            (picture, timing)
        }
        Model::Plasma(_) | Model::Diffraction(_) => {
            if view.light.is_some() {
                bail!("this medium emits its own light, so leave out --light");
            }
            let animation = Animation::perform(&painting, &library)?;
            let phase = view.phase.unwrap_or_default();
            let frame = |at| animation.view(at, area, view.longest);
            let picture = frame(phase);
            if let Some(count) = view.frames {
                animated(out, &picture, count, |i| {
                    frame(phase + f64::from(i) / f64::from(count))
                })
                .with_context(|| format!("cannot write {}", out.display()))?;
            }
            (picture, format!("{} on CPU", header.medium))
        }
    };
    if view.frames.is_none() {
        make_folder(out)
            .and_then(|()| fs::write(out, png(&picture)))
            .with_context(|| format!("cannot write {}", out.display()))?;
    }
    println!("{}", out.display());
    println!(
        "{} x {} pixels, {} marks; {device}, {:.0} ms in all",
        picture.width,
        picture.height,
        painting.marks.len(),
        started.elapsed().as_secs_f64() * 1e3,
    );
    Ok(())
}

/// Stream the loop one frame at a time. The endpoint is the start of the
/// next loop, so it is never encoded twice.
fn animated(out: &Path, first: &Picture, count: u16, frame: impl Fn(u16) -> Picture) -> Result<()> {
    make_folder(out)?;
    let mut file = tempfile::NamedTempFile::new_in(out.parent().unwrap_or(Path::new(".")))?;
    let mut encoder = png::Encoder::new(BufWriter::new(&mut file), first.width, first.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    encoder.set_animated(u32::from(count), 0)?;
    encoder.set_frame_delay(4, count)?;
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&first.rgba)?;
    for i in 1..count {
        writer.write_image_data(&frame(i).rgba)?;
    }
    writer.finish()?;
    file.persist(out)?;
    Ok(())
}
