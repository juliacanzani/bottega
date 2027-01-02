//! Perform a directory of scores, recording the canvas just before and after
//! each final mark. See research/stroke-reference/README.md for the protocol.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use bottega_engine::{Canvas, Kind, Library, Performance, Renderer, STANDARD_LIGHT, VERSION};
use bottega_studio::png;
use serde_json::json;

fn library(root: &Path) -> Result<Library> {
    let mut library = Library::default();
    for (kind, folder) in [
        (Kind::Tool, "tools"),
        (Kind::Medium, "media"),
        (Kind::Pigment, "pigments"),
        (Kind::Surface, "surfaces"),
        (Kind::Light, "lights"),
    ] {
        for entry in fs::read_dir(root.join(folder))? {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "toml")
                && let Some(name) = path.file_stem().and_then(|s| s.to_str())
            {
                library.add(kind, name, &fs::read_to_string(&path)?)?;
            }
        }
    }
    Ok(library)
}

fn sample(file: &Path, out: &Path, library: &Library, renderer: &Renderer) -> Result<()> {
    let score = bottega_score::parse(&fs::read_to_string(file)?)?;
    let (last, prefix) = score.marks.split_last().context("score has no marks")?;
    let mut performance = Performance::new(&score.header, library)?;
    for mark in prefix {
        performance.add(mark)?;
    }
    fs::create_dir_all(out)?;
    let medium = &library.media[&score.header.medium];
    let record = |canvas: &Canvas, name: &str| -> Result<f64> {
        let light = &library.lights[STANDARD_LIGHT];
        let picture = pollster::block_on(renderer.render(canvas, medium, light))?;
        fs::write(out.join(format!("{name}.png")), png(&picture))?;
        // Read the same film without directional relief or gloss. Useful when
        // white on white has more contrast from shading than from pigment.
        let mut diffuse = light.clone();
        diffuse.ambient = 1.0;
        let color = pollster::block_on(renderer.render(canvas, medium, &diffuse))?;
        fs::write(out.join(format!("{name}-diffuse.png")), png(&color))?;
        // Row-major paint thickness in meters, with no weave or lighting.
        let thickness: Vec<u8> = (0..canvas.rows * canvas.columns)
            .flat_map(|i| canvas.thickness(i).to_le_bytes())
            .collect();
        fs::write(out.join(format!("{name}.f32le")), thickness)?;
        Ok(canvas.paint_volume())
    };
    let before = record(performance.canvas(), "before")?;
    performance.add(last)?;
    let after = record(performance.canvas(), "after")?;
    let metadata = json!({
        "engine": VERSION, "device": renderer.device_name, "light": STANDARD_LIGHT,
        "cell_m": score.header.cell, "seed": score.header.seed, "marks": score.marks.len(),
        "columns": performance.canvas().columns, "rows": performance.canvas().rows,
        "tool": last.tool, "start_s": last.start,
        "before_m3": before, "after_m3": after, "loaded_m3": last.load
    });
    fs::write(
        out.join("sample.json"),
        serde_json::to_vec_pretty(&metadata)?,
    )?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    ensure!(args.len() == 3, "usage: stroke_probe CONFIGS SCORES OUTPUT");
    let library = library(Path::new(&args[0]))?;
    let renderer = pollster::block_on(Renderer::new())?;
    let mut files = fs::read_dir(&args[1])?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    files.retain(|file| file.extension().is_some_and(|e| e == "svg"));
    ensure!(!files.is_empty(), "no SVG scores found");
    files.sort();
    for file in &files {
        let out = Path::new(&args[2]).join(file.file_stem().context("missing score name")?);
        sample(file, &out, &library, &renderer)
            .with_context(|| format!("sampling {}", file.display()))?;
    }
    println!(
        "{} scores · engine {VERSION} · {}",
        files.len(),
        renderer.device_name
    );
    Ok(())
}
