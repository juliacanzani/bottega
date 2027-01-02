mod critique;
mod flow;
mod harness;
mod run;
mod sitting;

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use bottega_engine::{Kind, Library, Medium, STANDARD_LIGHT, VERSION, grid};
use bottega_score::{Header, MATERIAL, check_append_only, parse};
use bottega_studio::{Kit, Region, Studio, View, light, performer, play, png, serve};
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
        /// Part of the canvas: left,top,width,height in millimeters
        #[arg(long, value_parser = region)]
        region: Option<Region>,
        /// Shrink the picture so neither side is longer than this many pixels
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        longest: Option<u32>,
        /// Folder of tool, medium, pigment, surface and light configs
        #[arg(long, default_value = "configs")]
        configs: PathBuf,
    },
    /// Start a painting and serve it to one painter over MCP, on stdin and
    /// stdout
    Studio {
        /// The painting file to create. Notes go beside it.
        file: PathBuf,
        /// How many calls the painter may make
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        turns: u32,
        /// Name of the medium
        #[arg(long, default_value = "oil")]
        medium: String,
        /// Seed of everything that varies by chance
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Width and height in millimeters, such as 300x400 [default: the medium's own]
        #[arg(long, value_parser = size)]
        size: Option<[f64; 2]>,
        /// What to work on, by its name in configs/surfaces [default: the medium's own]
        #[arg(long)]
        surface: Option<String>,
        /// What the painter has to work with [default: the medium's usual kit]
        #[arg(long)]
        kit: Option<PathBuf>,
        /// Always clean brushes, one of each kind; drying and failure off
        #[arg(long)]
        no_constraints: bool,
        /// Folder of tool, medium, pigment, surface and light configs
        #[arg(long, default_value = "configs")]
        configs: PathBuf,
    },
    /// Make a painting of strokes that follow a flow field, and its picture
    Flow {
        /// The painting file to create. The picture goes beside it
        file: PathBuf,
        #[arg(long, value_enum, default_value_t)]
        style: flow::Style,
        #[command(flatten)]
        changes: flow::Changes,
        /// Write the painting file only
        #[arg(long)]
        no_picture: bool,
        /// Folder of tool, medium, pigment, surface and light configs
        #[arg(long, default_value = "configs")]
        configs: PathBuf,
    },
    /// Have an agent paint a picture, and keep a record of the run
    Run {
        /// What to paint
        prompt: String,
        /// How many calls the painter may make
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        turns: u32,
        /// Paint this number of the twelve ideas the painter begins with
        /// [default: the roll of a die]
        #[arg(long, value_name = "NUMBER", value_parser = clap::value_parser!(u32).range(1..=run::SIDES.into()))]
        die: Option<u32>,
        /// Have the painter paint the first thing it thinks of
        #[arg(long, conflicts_with = "die")]
        no_die: bool,
        /// The agent program that paints
        #[arg(long, value_enum, default_value_t)]
        harness: harness::Harness,
        /// Model the harness should use [default: the harness's own]
        #[arg(long)]
        model: Option<String>,
        /// Stop the run after this many minutes
        #[arg(long, default_value_t = 120)]
        minutes: u64,
        /// Name of the medium
        #[arg(long, default_value = "oil")]
        medium: String,
        /// Width and height in millimeters, such as 300x400 [default: the medium's own]
        #[arg(long, value_parser = size)]
        size: Option<[f64; 2]>,
        /// What to work on, by its name in configs/surfaces [default: the medium's own]
        #[arg(long)]
        surface: Option<String>,
        /// What the painter has to work with [default: the medium's usual kit]
        #[arg(long)]
        kit: Option<PathBuf>,
        /// Always clean brushes, one of each kind; drying and failure off
        #[arg(long)]
        no_constraints: bool,
        /// The painter's instructions; give it again for each further file [default: those
        /// for the medium]
        #[arg(long)]
        instructions: Vec<PathBuf>,
        /// Folder that holds the runs, each in a folder of its own
        #[arg(long, default_value = "runs")]
        runs: PathBuf,
        /// Folder of tool, medium, pigment, surface and light configs
        #[arg(long, default_value = "configs")]
        configs: PathBuf,
        /// Program to start in place of the harness's usual one
        #[arg(long, hide = true)]
        program: Option<PathBuf>,
    },
    /// Have a critic list what is wrong with a run's picture
    ///
    /// The critic sees the picture and the prompt and nothing else. Its list
    /// goes into the run's folder, under critiques/.
    Critique {
        /// The run's folder
        run: PathBuf,
        /// The agent program that looks
        #[arg(long, value_enum, default_value_t)]
        harness: harness::Harness,
        /// Model the harness should use [default: the harness's own]
        #[arg(long)]
        model: Option<String>,
        /// Stop the critic after this many minutes
        #[arg(long, default_value_t = 10)]
        minutes: u64,
        /// The critic's instructions
        #[arg(long, default_value = "instructions/critic.md")]
        instructions: PathBuf,
        /// Program to start in place of the harness's usual one
        #[arg(long, hide = true)]
        program: Option<PathBuf>,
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
            region,
            longest,
            configs,
        } => {
            let out = out.unwrap_or_else(|| file.with_extension("png"));
            render(&file, &out, &light, region, longest, &configs)
        }
        Command::Studio {
            file,
            turns,
            medium,
            seed,
            size,
            surface,
            kit,
            no_constraints,
            configs,
        } => {
            let kit = (!no_constraints).then(|| kit.unwrap_or_else(|| usual_kit(&medium)));
            let sheet = Sheet { size, surface };
            studio(&file, turns, medium, seed, sheet, kit.as_deref(), &configs)
        }
        Command::Flow {
            file,
            style,
            changes,
            no_picture,
            configs,
        } => {
            let text = flow::painting(style, &changes, &library(&configs)?)?;
            make_folder(&file)
                .and_then(|()| fs::File::create_new(&file))
                .and_then(|mut f| f.write_all(text.as_bytes()))
                .with_context(|| format!("cannot create {}", file.display()))?;
            println!("{}", file.display());
            if no_picture {
                return Ok(());
            }
            let picture = file.with_extension("png");
            render(&file, &picture, STANDARD_LIGHT, None, None, &configs)
        }
        Command::Run {
            prompt,
            turns,
            harness,
            model,
            minutes,
            instructions,
            runs,
            configs,
            program,
            die,
            no_die,
            medium,
            size,
            surface,
            kit,
            no_constraints,
        } => run::run(&run::Order {
            prompt,
            die: (!no_die).then(|| die.unwrap_or_else(run::roll)),
            turns,
            harness,
            model,
            limit: Duration::from_secs(minutes * 60),
            instructions: if instructions.is_empty() {
                usual_instructions(&medium)
            } else {
                instructions
            },
            runs,
            configs,
            kit: (!no_constraints).then(|| kit.unwrap_or_else(|| usual_kit(&medium))),
            medium,
            size,
            surface,
            program,
        }),
        Command::Critique {
            run,
            harness,
            model,
            minutes,
            instructions,
            program,
        } => critique::critique(&critique::Order {
            run,
            harness,
            model,
            limit: Duration::from_secs(minutes * 60),
            instructions,
            program,
        }),
        Command::Validate { file, since } => validate(&file, since.as_deref()),
    }
}

/// Makes the folder a file is to go in, if it is not there.
fn make_folder(file: &Path) -> std::io::Result<()> {
    file.parent().map_or(Ok(()), fs::create_dir_all)
}

/// The kit of a run that names no other.
fn usual_kit(medium: &str) -> PathBuf {
    PathBuf::from(match medium {
        "graphite" => "kits/pencils.toml",
        "conte" => "kits/conte.toml",
        _ => "kits/standard.toml",
    })
}

/// The instructions of a run that names no others.
fn usual_instructions(medium: &str) -> Vec<PathBuf> {
    let files: &[&str] = match medium {
        "graphite" => &["instructions/drawer.md", "instructions/pencils.md"],
        "conte" => &["instructions/drawer.md", "instructions/conte.md"],
        _ => &[
            "instructions/painter.md",
            "instructions/painter-handbook.md",
        ],
    };
    files.iter().map(PathBuf::from).collect()
}

fn find_medium<'a>(name: &str, library: &'a Library) -> Result<&'a Medium> {
    let medium = library.media.get(name);
    medium.with_context(|| format!("there is no medium named {name}"))
}

fn read_kit(file: &Path, library: &Library, medium: &str) -> Result<Kit> {
    let medium = find_medium(medium, library)?;
    let text =
        fs::read_to_string(file).with_context(|| format!("cannot read {}", file.display()))?;
    Kit::read(&text, library, medium)
        .map_err(|problem| anyhow::anyhow!("{}: {problem}", file.display()))
}

/// What a picture is made on, where that is not left to the medium.
struct Sheet {
    size: Option<[f64; 2]>,
    surface: Option<String>,
}

fn studio(
    file: &Path,
    turns: u32,
    medium: String,
    seed: u64,
    sheet: Sheet,
    kit: Option<&Path>,
    configs: &Path,
) -> Result<()> {
    // One studio lives as long as the program does.
    let library: &'static Library = Box::leak(Box::new(library(configs)?));
    let config = find_medium(&medium, library)?;
    let kit = kit
        .map(|file| read_kit(file, library, &medium))
        .transpose()?;
    let support = sheet
        .surface
        .unwrap_or_else(|| config.default_surface.clone());
    if !library.surfaces.contains_key(&support) {
        let names: Vec<_> = library.surfaces.keys().map(String::as_str).collect();
        bail!(
            "there is no surface named {support}; there are {}",
            names.join(", ")
        );
    }
    let [width, height] = sheet
        .size
        .map_or(config.sheet, |sides| sides.map(|side| side / 1e3));
    let header = Header {
        engine: VERSION.to_owned(),
        performer: MATERIAL.to_owned(),
        support,
        medium,
        seed,
        constraints: kit.is_some(),
        width,
        height,
        cell: config.cell,
    };
    let used = serve(Studio::create(file, header, library, kit)?, turns)
        .map_err(anyhow::Error::from_boxed)?;
    eprintln!("{}: {used} of {turns} turns used", file.display());
    Ok(())
}

/// Least and most side of a picture, in millimeters. More would take minutes to perform.
const SIDES: std::ops::RangeInclusive<f64> = 50.0..=600.0;

/// Width and height in millimeters.
fn size(text: &str) -> Result<[f64; 2], String> {
    let side = |side: &str| side.trim().parse().ok().filter(|side| SIDES.contains(side));
    text.split_once('x')
        .and_then(|(width, height)| Some([side(width)?, side(height)?]))
        .ok_or_else(|| {
            let (least, most) = (SIDES.start(), SIDES.end());
            format!("give width and height from {least} to {most} mm, such as 300x400")
        })
}

fn region(text: &str) -> Result<Region, String> {
    let sides: Vec<f64> = text
        .split(',')
        .map(|side| {
            side.trim()
                .parse()
                .map_err(|_| format!("{side} is not a number"))
        })
        .collect::<Result<_, _>>()?;
    match sides[..] {
        [left, top, width, height] => Ok(Region {
            left,
            top,
            width,
            height,
        }),
        _ => Err("give left,top,width,height".to_owned()),
    }
}

fn render(
    file: &Path,
    out: &Path,
    under: &str,
    region: Option<Region>,
    longest: Option<u32>,
    configs: &Path,
) -> Result<()> {
    let painting = parse(&read(file)?).with_context(|| file.display().to_string())?;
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
    let area = region
        .map(|region| {
            region
                .area(grid(header)?, header.cell)
                .context("the region lies off the canvas")
        })
        .transpose()?;
    let mut performer = performer(header, &library)?;
    light(&*performer, under).map_err(anyhow::Error::msg)?;

    let started = Instant::now();
    play(&mut *performer, &painting)?;
    let performed = started.elapsed();
    let view = View {
        light: under,
        area,
        longest,
    };
    let picture = performer.look(&view).map_err(anyhow::Error::msg)?;
    let lit = started.elapsed() - performed;
    make_folder(out)
        .and_then(|()| fs::write(out, png(&picture)))
        .with_context(|| format!("cannot write {}", out.display()))?;

    println!("{}", out.display());
    println!(
        "{} x {} pixels, {} marks; performed in {:.0} ms, lit in {:.0} ms on {}, {:.0} ms in all",
        picture.width,
        picture.height,
        painting.marks.len(),
        performed.as_secs_f64() * 1e3,
        lit.as_secs_f64() * 1e3,
        performer.device(),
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
        (Kind::Pencil, "pencils"),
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
