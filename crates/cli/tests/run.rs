//! Runs a painter that is a shell script standing in for Claude Code: it starts
//! the studio it was told to, sends calls written beforehand, and ends as the
//! test says. Needs a graphics device; a software one will do.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

struct Run {
    output: Output,
    folder: PathBuf,
    record: toml::Table,
    _runs: tempfile::TempDir,
}

/// Runs the script with a limit of three turns. `ending` is what it does once
/// its calls are answered.
fn run(calls: &[Value], ending: &str) -> Run {
    run_with(calls, ending, &[])
}

fn run_with(calls: &[Value], ending: &str, options: &[&str]) -> Run {
    let runs = tempfile::tempdir().unwrap();
    let mut requests = vec![
        json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": { "name": "scripted", "version": "0" },
        } }),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
    ];
    for (index, call) in calls.iter().enumerate() {
        requests.push(json!({
            "jsonrpc": "2.0", "id": index + 1, "method": "tools/call", "params": call,
        }));
    }
    let lines: Vec<String> = requests.iter().map(Value::to_string).collect();
    fs::write(runs.path().join("requests"), lines.join("\n") + "\n").unwrap();

    // The studio's command is read from the config the harness is given.
    let script = format!(
        r#"#!/bin/sh
asked="$*"
echo '{{"type":"system","subtype":"init","apiKeySource":"none","model":"scripted-1","claude_code_version":"0","mcp_servers":[{{"name":"studio","status":"connected"}}]}}'
while [ $# -gt 0 ]; do [ "$1" = --mcp-config ] && config=$2; shift; done
painting=$(grep -o '"[^"]*painting.svg"' "$config" | tr -d '"')
program=$(grep '"command"' "$config" | cut -d'"' -f4)
kit=$(grep -A1 -e '"--kit"' "$config" | tail -1 | cut -d'"' -f2)
medium=$(grep -A1 -e '"--medium"' "$config" | tail -1 | cut -d'"' -f2)
configs=$(grep -A1 -e '"--configs"' "$config" | tail -1 | cut -d'"' -f2)
if [ -n "$kit" ]; then set -- --kit "$kit"; else set -- --no-constraints; fi
log="${{painting%.svg}}.calls.jsonl"
{{ cat '{requests}'
  until [ "$(cat "$log" 2>/dev/null | wc -l)" -ge {count} ]; do sleep 0.1; done
}} | "$program" studio "$painting" --turns 3 --medium "$medium" --configs "$configs" "$@" > /dev/null
{ending}
"#,
        requests = runs.path().join("requests").display(),
        count = calls.len(),
    );
    let program = runs.path().join("painter.sh");
    fs::write(&program, script).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();

    let kept = runs.path().join("runs");
    let output = Command::new(env!("CARGO_BIN_EXE_bottega"))
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .env("ANTHROPIC_API_KEY", "must not reach the harness")
        .args(["run", "A red barn", "--turns", "3", "--minutes", "1"])
        .args(options)
        .arg("--runs")
        .arg(&kept)
        .arg("--program")
        .arg(&program)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let folder = fs::read_dir(&kept).unwrap().next().unwrap().unwrap().path();
    let record = fs::read_to_string(folder.join("run.toml")).unwrap();
    Run {
        output,
        folder,
        record: record.parse().unwrap(),
        _runs: runs,
    }
}

fn paint() -> Value {
    json!({ "name": "paint", "arguments": { "passage": [{
        "tool": "round-hog 1", "pigments": { "cadmium-red": 1 }, "load": 200,
        "strokes": [{ "points": [[50, 50], [150, 60]], "pressure": 1 }],
    }] } })
}

fn choose(tubes: &[&str]) -> Value {
    json!({ "name": "choose_tubes", "arguments": { "tubes": tubes } })
}

fn finish() -> Value {
    json!({ "name": "finish", "arguments": {} })
}

#[test]
fn a_plasma_run_keeps_its_own_score_and_instructions() {
    check_run("plasma", include_str!("../../../instructions/plasma.md"));
}

#[test]
fn a_diffraction_run_keeps_its_own_score_and_instructions() {
    check_run(
        "diffraction",
        include_str!("../../../instructions/diffraction.md"),
    );
}

fn check_run(medium: &str, guide: &str) {
    let run = run_with(
        &[choose(&["cadmium-red"]), paint(), finish()],
        "exit 0",
        &["--medium", medium],
    );
    let score = fs::read_to_string(run.folder.join("painting.svg")).unwrap();
    assert!(score.contains(&format!("b:medium=\"{medium}\"")));
    let instructions = fs::read_to_string(run.folder.join("instructions.md")).unwrap();
    assert_eq!(instructions, guide);
    assert!(run.folder.join("painting.png").exists());
}

#[test]
fn a_painter_that_finishes_early_leaves_a_whole_run() {
    let run = run(&[choose(&["cadmium-red"]), paint()], "exit 0");
    assert_eq!(run.record["outcome"].as_str(), Some("left"));

    let run = self::run(&[choose(&["cadmium-red"]), paint(), finish()], "env");
    let text = |key: &str| run.record[key].as_str().unwrap();
    assert_eq!(text("outcome"), "finished");
    assert_eq!(text("prompt"), "A red barn");
    assert_eq!(text("model"), "scripted-1");
    assert_eq!(text("harness"), "claude-code");
    assert_eq!(text("painting"), "painting.svg");
    assert_eq!(run.record["turns_used"].as_integer(), Some(3));
    let tubes = |value: &toml::Value| value.as_array().unwrap().len();
    assert_eq!(run.record["tubes"][0].as_str(), Some("cadmium-red"));
    assert_eq!(tubes(&run.record["tubes"]), 1);
    assert_eq!(tubes(&run.record["kit"]["tubes"]), 10);
    let brushes = &run.record["kit"]["brushes"];
    assert_eq!(brushes["round-hog"].as_integer(), Some(3));
    assert_eq!(run.record["turn_limit"].as_integer(), Some(3));
    for file in [
        "painting.svg",
        "painting.png",
        "painting.notes.jsonl",
        "instructions.md",
    ] {
        assert!(run.folder.join(file).exists(), "{file} is missing");
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let given = fs::read_to_string(run.folder.join("instructions.md")).unwrap();
    for file in ["painter.md", "painter-handbook.md"] {
        let text = fs::read_to_string(root.join("instructions").join(file)).unwrap();
        assert!(given.contains(&text), "{file} was not handed over whole");
    }
    let said = fs::read_to_string(run.folder.join("transcript.jsonl")).unwrap();
    assert!(said.contains("HOME="), "{said}");
    assert!(!said.contains("must not reach"), "a paid key was passed on");
    assert!(String::from_utf8_lossy(&run.output.stdout).contains("turns_used = 3"));
}

#[test]
fn a_die_picks_the_idea_unless_told_not_to() {
    let said = |options: &[&str]| {
        let run = run_with(&[], r#"echo "asked: $asked""#, options);
        let said = fs::read_to_string(run.folder.join("transcript.jsonl")).unwrap();
        (
            run.record.get("die").and_then(toml::Value::as_integer),
            said,
        )
    };
    let (die, told) = said(&["--die", "7"]);
    assert_eq!(die, Some(7));
    assert!(told.contains("The die shows 7."), "{told}");

    let (die, told) = said(&[]);
    let number = die.unwrap();
    assert!((1..=12).contains(&number));
    assert!(told.contains(&format!("The die shows {number}.")), "{told}");

    let (die, told) = said(&["--no-die"]);
    assert_eq!(die, None);
    assert!(
        told.contains("A red barn") && !told.contains("The die"),
        "{told}"
    );
}

#[test]
fn a_painter_that_runs_out_of_turns_is_recorded_so() {
    let mut preview = paint();
    preview["name"] = json!("preview");
    let run = run(
        &[
            choose(&["cadmium-red"]),
            paint(),
            preview,
            paint(),
            paint(),
            finish(),
        ],
        "exit 0",
    );
    assert_eq!(run.record["outcome"].as_str(), Some("turn-limit"));
    assert_eq!(run.record["turns_used"].as_integer(), Some(3));
    let painting = fs::read_to_string(run.folder.join("painting.svg")).unwrap();
    assert_eq!(painting.matches("<path").count(), 2);
}

#[test]
fn a_harness_that_fails_or_would_cost_money_leaves_what_was_painted() {
    let crashed = run(&[choose(&["cadmium-red"]), paint()], "kill -9 $$");
    assert_eq!(crashed.record["outcome"].as_str(), Some("stopped"));
    let problem = crashed.record["problem"].as_str().unwrap();
    assert!(problem.contains("signal: 9"), "{problem}");
    assert!(crashed.folder.join("painting.png").exists());

    let over = r#"echo '{"type":"rate_limit_event","rate_limit_info":{"isUsingOverage":true}}'
exec sleep 50"#;
    let paid = run(&[choose(&["cadmium-red"]), paint()], over);
    assert_eq!(paid.record["outcome"].as_str(), Some("stopped"));
    let problem = paid.record["problem"].as_str().unwrap();
    assert!(problem.contains("cost money"), "{problem}");
    assert!(paid.record["seconds"].as_float().unwrap() < 40.0);
}

#[test]
fn a_run_without_constraints_has_no_kit() {
    let mut plain = paint();
    plain["arguments"]["passage"][0]["tool"] = json!("round-hog");
    let run = run_with(&[plain], "exit 0", &["--no-constraints"]);
    assert!(!run.record.contains_key("kit") && !run.record.contains_key("tubes"));
    let painting = fs::read_to_string(run.folder.join("painting.svg")).unwrap();
    assert!(painting.contains("b:constraints=\"off\""));
    assert_eq!(painting.matches("<path").count(), 1);
}
