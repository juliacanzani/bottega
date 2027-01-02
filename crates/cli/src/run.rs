//! One run: a painter, a painting and the record of how it went.

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use bottega_engine::STANDARD_LIGHT;
use bottega_studio::{Call, Kit, Log};
use serde::Serialize;

use crate::harness::{Harness, Painter, Role, Tokens};
use crate::sitting::sit;

/// The painting's name in a run's folder.
const PAINTING: &str = "painting.svg";

/// Sides of the die that picks which of a painter's ideas it paints.
pub const SIDES: u32 = 12;

pub fn roll() -> u32 {
    fastrand::u32(1..=SIDES)
}

pub struct Order {
    pub prompt: String,
    /// What the die shows, if one is used (D61).
    pub die: Option<u32>,
    pub turns: u32,
    pub harness: Harness,
    pub model: Option<String>,
    /// Longest the run may take.
    pub limit: Duration,
    /// Files the painter is given as one, in this order.
    pub instructions: Vec<PathBuf>,
    pub runs: PathBuf,
    pub configs: PathBuf,
    pub medium: String,
    /// Width and height in millimeters. None leaves them to the medium.
    pub size: Option<[f64; 2]>,
    /// None leaves it to the medium.
    pub surface: Option<String>,
    /// None turns constraints off.
    pub kit: Option<PathBuf>,
    pub program: Option<PathBuf>,
}

/// What is needed to compare runs (D30, D41). What the painting file holds is
/// not repeated here.
#[derive(Serialize)]
struct Record<'a> {
    run: &'a str,
    date: String,
    prompt: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    die: Option<u32>,
    mode: &'static str,
    outcome: Outcome,
    #[serde(skip_serializing_if = "Option::is_none")]
    problem: Option<String>,
    turn_limit: u32,
    turns_used: u32,
    /// From the start of the harness to its end.
    seconds: f64,
    /// Of those, how long the studio worked.
    studio_seconds: f64,
    /// How often the model answered.
    steps: u32,
    /// What the tokens would cost at the provider's prices, in US dollars.
    /// Nothing is charged for them (D26).
    #[serde(skip_serializing_if = "Option::is_none")]
    list_price: Option<f64>,
    harness: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    harness_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    painting: Option<&'static str>,
    /// Those the painter chose from its kit, in the order it took them.
    #[serde(skip_serializing_if = "Option::is_none")]
    tubes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tokens: Option<Tokens>,
    /// What the painter had to work with, with constraints on.
    #[serde(skip_serializing_if = "Option::is_none")]
    kit: Option<Kit>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum Outcome {
    /// The painter declared the painting finished.
    Finished,
    /// The painter used every turn.
    TurnLimit,
    /// The painter left without finishing.
    Left,
    /// The harness failed or was stopped.
    Stopped,
}

pub fn run(order: &Order) -> Result<()> {
    // Read first, so that a mistake in it costs nothing.
    let library = crate::library(&order.configs)?;
    let kit = order
        .kit
        .as_ref()
        .map(|file| crate::read_kit(file, &library, &order.medium))
        .transpose()?;
    let now = jiff::ZonedDateTime::now();
    let id = now.strftime("%Y-%m-%d-%H%M%S").to_string();
    fs::create_dir_all(&order.runs)?;
    let folder = fs::canonicalize(&order.runs)?.join(&id);
    fs::create_dir(&folder).with_context(|| format!("cannot create {}", folder.display()))?;
    // Kept with the run, since their wording may change between runs.
    let instructions = folder.join("instructions.md");
    let parts: Vec<String> = order
        .instructions
        .iter()
        .map(|file| {
            fs::read_to_string(file).with_context(|| format!("cannot read {}", file.display()))
        })
        .collect::<Result<_>>()?;
    fs::write(&instructions, parts.join("\n"))?;
    println!("{}", folder.display());

    let painting = folder.join(PAINTING);
    let mut studio = vec![
        std::env::current_exe()?.into_os_string(),
        "studio".into(),
        painting.clone().into_os_string(),
        "--turns".into(),
        order.turns.to_string().into(),
        "--configs".into(),
        fs::canonicalize(&order.configs)?.into_os_string(),
        "--medium".into(),
        order.medium.clone().into(),
    ];
    if let Some([width, height]) = order.size {
        let size = format!("{width}x{height}");
        studio.extend(["--size".into(), size.into()]);
    }
    if let Some(surface) = &order.surface {
        studio.extend(["--surface".into(), surface.into()]);
    }
    match &order.kit {
        Some(file) => studio.extend(["--kit".into(), fs::canonicalize(file)?.into_os_string()]),
        None => studio.push("--no-constraints".into()),
    }
    // What the painter does with the number is in its instructions.
    let prompt = match order.die {
        Some(number) => format!("{}\n\nThe die shows {number}.", order.prompt),
        None => order.prompt.clone(),
    };
    let painter = Painter {
        prompt: &prompt,
        model: order.model.as_deref(),
        instructions: &instructions,
        studio: &studio,
        folder: &folder,
        program: order.program.as_ref(),
    };

    let started = Instant::now();
    let command = order.harness.painter(&painter)?;
    let sitting = sit(
        order.harness,
        Role::Painter,
        command,
        None,
        order.limit,
        &folder,
    )?;
    let seconds = started.elapsed().as_secs_f64();

    let calls = Log::read_closed(&painting)?;
    let painted = calls.is_some();
    let calls = calls.unwrap_or_default();
    let outcome = outcome(&calls, order.turns, sitting.trouble.is_some());
    let record = Record {
        run: &id,
        date: now.timestamp().strftime("%Y-%m-%dT%H:%M:%SZ").to_string(),
        prompt: &order.prompt,
        die: order.die,
        mode: "studio",
        outcome,
        problem: sitting.trouble,
        turn_limit: order.turns,
        turns_used: turns_used(&calls),
        seconds: tenths(seconds),
        studio_seconds: tenths(calls.iter().map(|call| call.seconds).sum()),
        steps: sitting.used.steps,
        list_price: sitting
            .used
            .list_price
            .map(|price| (price * 100.0).round() / 100.0),
        harness: order.harness.name(),
        harness_version: sitting.version,
        model: sitting.model,
        painting: painted.then_some(PAINTING),
        tubes: kit
            .as_ref()
            .filter(|kit| !kit.tubes.is_empty())
            .map(|_| tubes(&calls)),
        tokens: sitting.used.tokens,
        kit,
    };
    let text = toml::to_string(&record)?;
    fs::write(folder.join("run.toml"), &text)?;
    print!("{text}");
    if painted {
        let show = |picture: &str, light: &str| {
            let picture = folder.join(picture);
            crate::render(&painting, &picture, light, None, None, &order.configs)
        };
        show("painting.png", STANDARD_LIGHT)?;
        if library.media[&order.medium].is_dry() {
            show("sheen.png", "sheen")?;
        }
    }
    Ok(())
}

fn turns_used(calls: &[Call]) -> u32 {
    calls.last().map_or(0, |call| call.turn)
}

fn tubes(calls: &[Call]) -> Vec<String> {
    let mut tubes = Vec::new();
    for tube in calls
        .iter()
        .filter_map(|call| call.tubes.as_ref())
        .flatten()
    {
        if !tubes.contains(tube) {
            tubes.push(tube.clone());
        }
    }
    tubes
}

fn outcome(calls: &[Call], turns: u32, trouble: bool) -> Outcome {
    if calls
        .iter()
        .any(|call| call.tool == "finish" && !call.failed)
    {
        Outcome::Finished
    } else if turns_used(calls) >= turns {
        Outcome::TurnLimit
    } else if trouble {
        Outcome::Stopped
    } else {
        Outcome::Left
    }
}

fn tenths(seconds: f64) -> f64 {
    (seconds * 10.0).round() / 10.0
}
