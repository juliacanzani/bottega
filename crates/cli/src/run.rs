//! One run: a painter, a painting and the record of how it went.

use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use bottega_engine::STANDARD_LIGHT;
use bottega_studio::{Call, Log};
use serde::Serialize;

use crate::harness::{Event, Harness, Painter};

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
    harness: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    harness_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    painting: Option<&'static str>,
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

/// How the harness's part of a run went.
#[derive(Default)]
struct Sitting {
    model: Option<String>,
    version: Option<String>,
    trouble: Option<String>,
}

pub fn run(order: &Order) -> Result<()> {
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
    let studio = [
        std::env::current_exe()?.into_os_string(),
        "studio".into(),
        painting.clone().into_os_string(),
        "--turns".into(),
        order.turns.to_string().into(),
        "--configs".into(),
        fs::canonicalize(&order.configs)?.into_os_string(),
    ];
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
    let sitting = sit(order, &painter, &folder)?;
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
        harness: order.harness.name(),
        harness_version: sitting.version,
        model: sitting.model,
        painting: painted.then_some(PAINTING),
    };
    let text = toml::to_string(&record)?;
    fs::write(folder.join("run.toml"), &text)?;
    print!("{text}");
    if painted {
        let picture = painting.with_extension("png");
        crate::render(
            &painting,
            &picture,
            STANDARD_LIGHT,
            None,
            None,
            &order.configs,
        )?;
    }
    Ok(())
}

fn turns_used(calls: &[Call]) -> u32 {
    calls.last().map_or(0, |call| call.turn)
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

/// Starts the harness and stays until it ends, or has to be stopped. Keeps all
/// it says.
fn sit(order: &Order, painter: &Painter, folder: &Path) -> Result<Sitting> {
    // Somewhere with no files, so none can steer the painter.
    let empty = tempfile::tempdir()?;
    let mut command = order.harness.command(painter)?;
    let mut harness = command
        .current_dir(empty.path())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(File::create(folder.join("harness-errors.txt"))?)
        .spawn()
        .with_context(|| format!("cannot start {}", command.get_program().display()))?;

    let output = BufReader::new(harness.stdout.take().expect("stdout is piped"));
    let (send, lines) = mpsc::channel();
    thread::spawn(move || {
        for line in output.lines().map_while(Result::ok) {
            if send.send(line).is_err() {
                break;
            }
        }
    });

    let mut transcript = File::create(folder.join("transcript.jsonl"))?;
    let mut sitting = Sitting::default();
    let end = Instant::now() + order.limit;
    loop {
        match lines.recv_timeout(end.saturating_duration_since(Instant::now())) {
            Ok(line) => {
                writeln!(transcript, "{line}")?;
                match order.harness.read(&line) {
                    Some(Event::Started { model, version }) => {
                        sitting.model = Some(model);
                        sitting.version = Some(version);
                    }
                    Some(Event::Trouble(problem)) => {
                        sitting.trouble = Some(problem);
                        break;
                    }
                    None => {}
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                let minutes = order.limit.as_secs() / 60;
                sitting.trouble = Some(format!("stopped after {minutes} minutes"));
                break;
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    let status = close(harness, sitting.trouble.is_some())?;
    if sitting.trouble.is_none() && !status.success() {
        sitting.trouble = Some(format!("the harness ended with {status}"));
    }
    Ok(sitting)
}

/// Ends the harness if it has to be stopped. Its studio closes with it.
fn close(mut harness: Child, stop: bool) -> Result<std::process::ExitStatus> {
    if stop {
        // It may have ended by itself already.
        let _ = harness.kill();
    }
    Ok(harness.wait()?)
}
