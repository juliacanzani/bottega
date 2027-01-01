//! One harness at work, from its start to its end.

use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use serde_json::Value;

use crate::harness::{Event, Harness, Role, Use};

/// How a harness's part went.
#[derive(Default)]
pub struct Sitting {
    pub model: Option<String>,
    pub version: Option<String>,
    pub trouble: Option<String>,
    /// What it answered, if it was asked for an answer in a set form.
    pub answer: Option<Value>,
    pub used: Use,
}

/// Starts a harness and stays until it ends, or has to be stopped. Keeps all
/// it says in `folder`. `message` is sent to its standard input.
pub fn sit(
    harness: Harness,
    role: Role,
    mut command: Command,
    message: Option<String>,
    limit: Duration,
    folder: &Path,
) -> Result<Sitting> {
    // Somewhere with no files, so none can steer it.
    let empty = tempfile::tempdir()?;
    let mut child = command
        .current_dir(empty.path())
        .stdin(if message.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(File::create(folder.join("harness-errors.txt"))?)
        .spawn()
        .with_context(|| format!("cannot start {}", command.get_program().display()))?;
    if let Some(message) = message {
        let mut input = child.stdin.take().expect("stdin is piped");
        // On its own, since a harness that is slow to read must not hold up
        // the time limit. One that stops reading shows it in how it ends.
        thread::spawn(move || {
            let _ = input.write_all(message.as_bytes());
        });
    }

    let output = BufReader::new(child.stdout.take().expect("stdout is piped"));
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
    let end = Instant::now() + limit;
    loop {
        match lines.recv_timeout(end.saturating_duration_since(Instant::now())) {
            Ok(line) => {
                writeln!(transcript, "{line}")?;
                harness.count(&line, &mut sitting.used);
                match harness.read(role, &line) {
                    Some(Event::Started { model, version }) => {
                        sitting.model = Some(model);
                        sitting.version = Some(version);
                    }
                    Some(Event::Answer(answer)) => sitting.answer = Some(answer),
                    Some(Event::Trouble(problem)) => {
                        sitting.trouble = Some(problem);
                        break;
                    }
                    None => {}
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                let minutes = limit.as_secs() / 60;
                sitting.trouble = Some(format!("stopped after {minutes} minutes"));
                break;
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    let status = close(child, sitting.trouble.is_some())?;
    if sitting.trouble.is_none() && !status.success() {
        sitting.trouble = Some(format!("the harness ended with {status}"));
    }
    Ok(sitting)
}

fn close(mut harness: Child, stop: bool) -> Result<ExitStatus> {
    if stop {
        // It may have ended by itself already.
        let _ = harness.kill();
    }
    Ok(harness.wait()?)
}
