use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Context, Result, bail};
use bottega_engine::{Kind, Library, Picture, Renderer, STANDARD_LIGHT, VERSION, perform};
use bottega_score::{check_append_only, parse};
use clap::{Parser, Subcommand};

/// A local studio where AI agents paint with simulated physical media.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Perform a painting file into a PNG
    Render {
        file: PathBuf,
        /// Where to write the picture [default: the file's name with .png]
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// Name of the light to see it under
        #[arg(long, default_value = STANDARD_LIGHT)]
        light: String,
        /// Folder of tool, medium, pigment, surface and light configs
        #[arg(long, default_value = "configs")]
        configs: PathBuf,
    },
    /// Check a painting file without performing it
    Validate {
        file: PathBuf,
        /// An earlier state of the same Studio painting, which the file may
        /// only have added to
        #[arg(long)]
        since: Option<PathBuf>,
    },
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Render {
            file,
            out,
            light,
            configs,
        } => {
            let out = out.unwrap_or_else(|| file.with_extension("png"));
            render(&file, &out, &light, &configs)
        }
        Command::Validate { file, since } => validate(&file, since.as_deref()),
    }
}

fn render(file: &Path, out: &Path, light: &str, configs: &Path) -> Result<()> {
    let painting = parse(&read(file)?).with_context(|| file.display().to_string())?;
    let header = &painting.header;
    if header.engine != VERSION {
        eprintln!(
            "note: painted with engine {}, performed with {VERSION}; the picture may differ",
            header.engine
        );
    }
    let library = library(configs)?;
    let Some(light) = library.lights.get(light) else {
        bail!("there is no light named {light}");
    };

    let started = Instant::now();
    let canvas = perform(&painting, &library)?;
    let performed = started.elapsed();

    let medium = &library.media[&header.medium];
    let renderer = pollster::block_on(Renderer::new())?;
    let ready = Instant::now();
    let picture = pollster::block_on(renderer.render(&canvas, medium, light))?;
    let lit = ready.elapsed();
    write_png(out, &picture)?;

    println!("{}", out.display());
    println!(
        "{} x {} pixels, {} marks; performed in {:.0} ms, lit in {:.0} ms on {}, {:.0} ms in all",
        picture.width,
        picture.height,
        painting.marks.len(),
        performed.as_secs_f64() * 1e3,
        lit.as_secs_f64() * 1e3,
        renderer.device_name,
        started.elapsed().as_secs_f64() * 1e3,
    );
    Ok(())
}

fn validate(file: &Path, since: Option<&Path>) -> Result<()> {
    let text = read(file)?;
    let painting = parse(&text).with_context(|| file.display().to_string())?;
    if let Some(since) = since {
        check_append_only(&read(since)?, &text).with_context(|| file.display().to_string())?;
    }
    println!("valid, {} marks", painting.marks.len());
    Ok(())
}

fn read(file: &Path) -> Result<String> {
    fs::read_to_string(file).with_context(|| format!("cannot read {}", file.display()))
}

/// Reads every config in the folder. A config's name is its file's name.
fn library(folder: &Path) -> Result<Library> {
    let mut library = Library::default();
    for (kind, name) in [
        (Kind::Tool, "tools"),
        (Kind::Medium, "media"),
        (Kind::Pigment, "pigments"),
        (Kind::Surface, "surfaces"),
        (Kind::Light, "lights"),
    ] {
        let folder = folder.join(name);
        let entries = fs::read_dir(&folder)
            .with_context(|| format!("cannot read configs in {}", folder.display()))?;
        for entry in entries {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "toml")
                && let Some(name) = path.file_stem().and_then(|s| s.to_str())
            {
                library.add(kind, name, &read(&path)?)?;
            }
        }
    }
    Ok(library)
}

fn write_png(path: &Path, picture: &Picture) -> Result<()> {
    let file =
        fs::File::create(path).with_context(|| format!("cannot write {}", path.display()))?;
    let mut encoder =
        png::Encoder::new(std::io::BufWriter::new(file), picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&picture.rgba)?;
    writer.finish()?;
    Ok(())
}
