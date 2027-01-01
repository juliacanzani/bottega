//! Runs a critic that is a shell script standing in for Claude Code.
#![cfg(unix)]

use std::fs;
use std::io::BufWriter;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use base64::Engine;
use base64::prelude::BASE64_STANDARD as BASE64;
use serde_json::{Value, json};

/// A run's folder holding what a critic may see, and what it must not.
fn finished_run() -> tempfile::TempDir {
    let run = tempfile::tempdir().unwrap();
    let file = fs::File::create(run.path().join("painting.png")).unwrap();
    let mut encoder = png::Encoder::new(BufWriter::new(file), 2000, 1000);
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header().unwrap();
    writer
        .write_image_data(&[200, 30, 30].repeat(2000 * 1000))
        .unwrap();
    let record = "prompt = \"A red barn\"\nmodel = \"secret-painter\"\n";
    fs::write(run.path().join("run.toml"), record).unwrap();
    fs::write(run.path().join("painting.notes.jsonl"), "secret note").unwrap();
    run
}

/// The critic says how it was started and what it was sent, then `ending`.
fn critique(run: &Path, tools: &str, ending: &str) -> Output {
    let script = format!(
        r#"#!/bin/sh
echo '{{"type":"system","subtype":"init","apiKeySource":"none","model":"scripted-1","claude_code_version":"0","tools":{tools},"mcp_servers":[]}}'
echo "arguments: $*"
echo "files here: $(ls -A | wc -l)"
cat
{ending}
"#
    );
    let program = run.join("critic.sh");
    fs::write(&program, script).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    Command::new(env!("CARGO_BIN_EXE_bottega"))
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .env("ANTHROPIC_API_KEY", "must not reach the harness")
        .args(["critique", "--minutes", "1", "--program"])
        .arg(&program)
        .arg(run)
        .output()
        .unwrap()
}

fn answer(list: &Value) -> String {
    let result = json!({ "type": "result", "is_error": false, "structured_output": list });
    format!("echo '{result}'")
}

/// The only critique in a run's folder.
fn folder(run: &Path) -> PathBuf {
    let mut all = fs::read_dir(run.join("critiques")).unwrap();
    let folder = all.next().unwrap().unwrap().path();
    assert!(all.next().is_none());
    folder
}

#[test]
fn a_critic_gets_the_picture_and_the_prompt_and_leaves_a_marked_list() {
    let run = finished_run();
    let list = json!({ "defects": [
        { "kind": "craft", "where": "the door", "box": [10, 20, 30, 40.5], "description": "Too dark." },
        { "kind": "tool", "where": "the sky", "box": [0, 0, 100, 30], "description": "Even grooves." },
    ] });
    let output = critique(run.path(), r#"["StructuredOutput"]"#, &answer(&list));
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{error}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("1. [craft] the door: Too dark."));

    let folder = folder(run.path());
    let text = fs::read_to_string(folder.join("critique.toml")).unwrap();
    let critique: toml::Table = text.parse().unwrap();
    assert_eq!(critique["model"].as_str(), Some("scripted-1"));
    let defects = critique["defects"].as_array().unwrap();
    let kinds: Vec<_> = defects.iter().map(|d| d["kind"].as_str()).collect();
    assert_eq!(kinds, [Some("craft"), Some("tool")]);
    assert_eq!(defects[0]["box"][3].as_float(), Some(40.5));
    assert!(folder.join("instructions.md").exists());

    let said = fs::read_to_string(folder.join("transcript.jsonl")).unwrap();
    for hidden in ["secret", "painting.", "--mcp-config", "--allowedTools"] {
        assert!(!said.contains(hidden), "the critic could see {hidden}");
    }
    let alone = said.lines().find(|l| l.starts_with("files here:")).unwrap();
    assert_eq!(alone.split_whitespace().last(), Some("0"));
    let sent: Value = said
        .lines()
        .find(|line| line.starts_with(r#"{"message""#) || line.contains(r#""type":"user""#))
        .map(|line| serde_json::from_str(line).unwrap())
        .unwrap();
    let content = &sent["message"]["content"];
    assert_eq!(content[1]["text"], "The painter was asked for: A red barn");
    let picture = BASE64
        .decode(content[0]["source"]["data"].as_str().unwrap())
        .unwrap();
    let info = png::Decoder::new(std::io::Cursor::new(picture))
        .read_info()
        .unwrap();
    assert_eq!((info.info().width, info.info().height), (1600, 800));
}

#[test]
fn a_critique_that_is_not_to_be_trusted_is_refused() {
    let fine = json!({ "defects": [] });
    let unmarked =
        json!({ "defects": [{ "where": "a", "box": [0, 0, 1, 1], "description": "b" }] });
    let only = r#"["StructuredOutput"]"#;
    for (tools, ending, problem) in [
        (
            r#"["Read","StructuredOutput"]"#,
            answer(&fine),
            "given tools",
        ),
        (only, answer(&unmarked), "malformed"),
        (only, String::new(), "gave no list"),
        (only, "exit 3".to_owned(), "exit status: 3"),
    ] {
        let run = finished_run();
        let output = critique(run.path(), tools, &ending);
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert!(error.contains(problem), "{error}");
        assert!(!folder(run.path()).join("critique.toml").exists());
    }
}
