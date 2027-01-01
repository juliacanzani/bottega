//! Agent programs that can paint or criticize. This is the only code that
//! knows one harness from another (D25).

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use base64::Engine;
use base64::prelude::BASE64_STANDARD as BASE64;
use serde_json::Value;

#[derive(Debug, Clone, Copy, Default, clap::ValueEnum)]
pub enum Harness {
    /// Claude Code, on the subscription it is signed in to
    #[default]
    ClaudeCode,
}

/// What a harness was started for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Role {
    Painter,
    Critic,
}

/// What a harness needs to start a painter.
pub struct Painter<'a> {
    pub prompt: &'a str,
    pub model: Option<&'a str>,
    /// File holding the painter's instructions.
    pub instructions: &'a Path,
    /// The command that serves the studio.
    pub studio: &'a [OsString],
    /// Folder for files the harness has to be given.
    pub folder: &'a Path,
    /// Program to start in place of the usual one.
    pub program: Option<&'a PathBuf>,
}

/// What a harness needs to start a critic.
pub struct Critic<'a> {
    /// What the painter was asked for.
    pub prompt: &'a str,
    /// A PNG file.
    pub picture: &'a [u8],
    /// JSON Schema the answer has to follow.
    pub form: &'a Value,
    pub model: Option<&'a str>,
    pub instructions: &'a Path,
    pub program: Option<&'a PathBuf>,
}

/// Something worth knowing from a harness's output.
#[derive(Debug, PartialEq)]
pub enum Event {
    Started {
        model: String,
        version: String,
    },
    /// An answer in the form that was asked for.
    Answer(Value),
    /// The run must be stopped, or has failed, for this reason.
    Trouble(String),
}

impl Harness {
    pub fn name(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude-code",
        }
    }

    /// The command that starts a painter which can reach the studio and nothing
    /// else. Its output is one JSON value to a line.
    pub fn painter(self, painter: &Painter) -> std::io::Result<Command> {
        match self {
            Self::ClaudeCode => claude_code_painter(painter),
        }
    }

    /// The command that starts a critic, and the message to send it. The
    /// picture is in the message, so the critic needs no way to reach a file
    /// and is given none.
    pub fn critic(self, critic: &Critic) -> (Command, String) {
        match self {
            Self::ClaudeCode => claude_code_critic(critic),
        }
    }

    pub fn read(self, role: Role, line: &str) -> Option<Event> {
        match self {
            Self::ClaudeCode => read_claude_code(role, &serde_json::from_str(line).ok()?),
        }
    }
}

fn claude_code_painter(painter: &Painter) -> std::io::Result<Command> {
    let words: Vec<_> = painter.studio.iter().map(|w| w.to_string_lossy()).collect();
    let servers = painter.folder.join("mcp.json");
    let config = serde_json::json!({
        "mcpServers": { "studio": { "command": words[0], "args": words[1..] } },
    });
    std::fs::write(&servers, format!("{config:#}\n"))?;

    let mut command = claude_code(painter.program, painter.instructions, painter.model);
    command
        .args(["--print", painter.prompt])
        // The studio's tools and no others.
        .arg("--mcp-config")
        .arg(&servers)
        .args(["--allowedTools", "mcp__studio"]);
    Ok(command)
}

fn claude_code_critic(critic: &Critic) -> (Command, String) {
    let mut command = claude_code(critic.program, critic.instructions, critic.model);
    command
        .args(["--print", "--input-format", "stream-json"])
        .args(["--json-schema", &critic.form.to_string()]);
    let message = serde_json::json!({ "type": "user", "message": { "role": "user", "content": [
        { "type": "image", "source": {
            "type": "base64", "media_type": "image/png", "data": BASE64.encode(critic.picture),
        } },
        { "type": "text", "text": format!("The painter was asked for: {}", critic.prompt) },
    ] } });
    (command, format!("{message}\n"))
}

/// Claude Code with no tools and nothing from whoever runs it.
fn claude_code(program: Option<&PathBuf>, instructions: &Path, model: Option<&str>) -> Command {
    let mut command = Command::new(program.map_or(Path::new("claude"), PathBuf::as_path));
    command
        .arg("--system-prompt-file")
        .arg(instructions)
        .args(["--strict-mcp-config", "--tools", ""])
        .args(["--restricted", "--disable-slash-commands", "--no-chrome"])
        .arg("--no-session-persistence")
        .args(["--output-format", "stream-json", "--verbose"]);
    if let Some(model) = model {
        command.args(["--model", model]);
    }
    // A key in the environment would be used before the subscription (D26), so
    // only what the program needs to run is passed on.
    command.env_clear();
    for name in ["HOME", "PATH", "USER", "LANG", "TMPDIR"] {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    command
        .env("CLAUDE_CODE_DISABLE_CLAUDE_MDS", "1")
        .env("CLAUDE_CODE_DISABLE_AUTO_MEMORY", "1");
    command
}

fn read_claude_code(role: Role, event: &Value) -> Option<Event> {
    let text = |value: &Value| value.as_str().unwrap_or("unknown").to_owned();
    match event["type"].as_str()? {
        "system" if event["subtype"] == "init" => {
            let key = text(&event["apiKeySource"]);
            let connected = event["mcp_servers"]
                .as_array()
                .is_some_and(|all| all.iter().any(|s| s["status"] == "connected"));
            // All a critic may have is the way to hand in its answer.
            let blind = event["tools"]
                .as_array()
                .is_some_and(|all| all.iter().all(|tool| tool == "StructuredOutput"));
            Some(if key != "none" {
                Event::Trouble(format!("the harness would use a paid key, from {key}"))
            } else if role == Role::Painter && !connected {
                Event::Trouble("the harness could not reach the studio".to_owned())
            } else if role == Role::Critic && !blind {
                Event::Trouble(
                    "the critic was given tools, and may have only the picture".to_owned(),
                )
            } else {
                Event::Started {
                    model: text(&event["model"]),
                    version: text(&event["claude_code_version"]),
                }
            })
        }
        "rate_limit_event" if event["rate_limit_info"]["isUsingOverage"] == true => {
            Some(Event::Trouble(
                "the subscription's allowance is used up, and going on would cost money".to_owned(),
            ))
        }
        "result" if event["is_error"] == true => Some(Event::Trouble(text(&event["result"]))),
        "result" if !event["structured_output"].is_null() => {
            Some(Event::Answer(event["structured_output"].clone()))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_code_is_stopped_before_it_costs_money() {
        let read = |line: &str| Harness::ClaudeCode.read(Role::Painter, line);
        let init = |key: &str| {
            format!(
                r#"{{"type":"system","subtype":"init","apiKeySource":"{key}","model":"m",
                "claude_code_version":"2","mcp_servers":[{{"name":"studio","status":"connected"}}]}}"#
            )
        };
        let started = Event::Started {
            model: "m".to_owned(),
            version: "2".to_owned(),
        };
        assert_eq!(read(&init("none")), Some(started));
        assert!(matches!(
            read(&init("ANTHROPIC_API_KEY")),
            Some(Event::Trouble(_))
        ));

        let limit = |over: bool| {
            format!(
                r#"{{"type":"rate_limit_event","rate_limit_info":{{"isUsingOverage":{over}}}}}"#
            )
        };
        assert_eq!(read(&limit(false)), None);
        assert!(matches!(read(&limit(true)), Some(Event::Trouble(_))));
        assert_eq!(read("not json"), None);
    }
}
