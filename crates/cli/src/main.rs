mod critique;
mod flow;
mod harness;
mod render;
mod run;
mod sitting;

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use bottega_engine::{Kind, Library, VERSION};
use bottega_score::{Header, check_append_only, parse};
use bottega_studio::{Kit, Region, Studio, serve};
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
        #[command(flatten)]
        view: render::View,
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
        /// What the painter has to work with
        #[arg(long, default_value = KIT)]
        kit: PathBuf,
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
        /// Name of the medium
        #[arg(long, default_value = "oil")]
        medium: String,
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
        /// What the painter has to work with
        #[arg(long, default_value = KIT)]
        kit: PathBuf,
        /// Always clean brushes, one of each kind; drying and failure off
        #[arg(long)]
        no_constraints: bool,
        /// Replace the medium's instructions. Repeat for each further file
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
            view,
            configs,
        } => {
            let out = out.unwrap_or_else(|| file.with_extension("png"));
            render::render(&file, &out, &view, &configs)
        }
        Command::Studio {
            file,
            turns,
            medium,
            seed,
            kit,
            no_constraints,
            configs,
        } => {
            let kit = (!no_constraints).then_some(&*kit);
            studio(&file, turns, medium, seed, kit, &configs)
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
            render::render(&file, &picture, &render::View::default(), &configs)
        }
        Command::Run {
            prompt,
            medium,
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
            kit,
            no_constraints,
        } => run::run(&run::Order {
            prompt,
            medium,
            die: (!no_die).then(|| die.unwrap_or_else(run::roll)),
            turns,
            harness,
            model,
            limit: Duration::from_secs(minutes * 60),
            instructions,
            runs,
            configs,
            kit: (!no_constraints).then_some(kit),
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
const KIT: &str = "kits/standard.toml";

fn read_kit(file: &Path, library: &Library) -> Result<Kit> {
    let text =
        fs::read_to_string(file).with_context(|| format!("cannot read {}", file.display()))?;
    Kit::read(&text, library).map_err(|problem| anyhow::anyhow!("{}: {problem}", file.display()))
}

/// Width, height and cell of a new canvas, in meters (D49).
const CANVAS: (f64, f64, f64) = (0.4, 0.3, 0.00015);

fn studio(
    file: &Path,
    turns: u32,
    medium: String,
    seed: u64,
    kit: Option<&Path>,
    configs: &Path,
) -> Result<()> {
    // One studio lives as long as the program does.
    let library: &'static Library = Box::leak(Box::new(library(configs)?));
    let Some(config) = library.media.get(&medium) else {
        bail!("there is no medium named {medium}");
    };
    let kit = kit.map(|file| read_kit(file, library)).transpose()?;
    let (width, height, cell) = CANVAS;
    let header = Header {
        engine: VERSION.to_owned(),
        support: config.default_surface.clone(),
        medium,
        seed,
        constraints: kit.is_some(),
        width,
        height,
        cell,
    };
    let used = serve(Studio::create(file, header, library, kit)?, turns)
        .map_err(anyhow::Error::from_boxed)?;
    eprintln!("{}: {used} of {turns} turns used", file.display());
    Ok(())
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
