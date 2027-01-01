//! Agent programs that can paint. This is the only code that knows one harness
//! from another (D25).

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

#[derive(Debug, Clone, Copy, Default, clap::ValueEnum)]
pub enum Harness {
    /// Claude Code, on the subscription it is signed in to
    #[default]
    ClaudeCode,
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

/// Something worth knowing from a harness's output.
#[derive(Debug, PartialEq)]
pub enum Event {
    Started {
        model: String,
        version: String,
    },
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
    pub fn command(self, painter: &Painter) -> std::io::Result<Command> {
        match self {
            Self::ClaudeCode => claude_code(painter),
        }
    }

    pub fn read(self, line: &str) -> Option<Event> {
        match self {
            Self::ClaudeCode => read_claude_code(&serde_json::from_str(line).ok()?),
        }
    }
}

fn claude_code(painter: &Painter) -> std::io::Result<Command> {
    let words: Vec<_> = painter.studio.iter().map(|w| w.to_string_lossy()).collect();
    let servers = painter.folder.join("mcp.json");
    let config = serde_json::json!({
        "mcpServers": { "studio": { "command": words[0], "args": words[1..] } },
    });
    std::fs::write(&servers, format!("{config:#}\n"))?;

    let program = painter
        .program
        .map_or(Path::new("claude"), PathBuf::as_path);
    let mut command = Command::new(program);
    command
        .args(["--print", painter.prompt])
        .arg("--system-prompt-file")
        .arg(painter.instructions)
        // The studio's tools and no others.
        .arg("--mcp-config")
        .arg(&servers)
        .args(["--strict-mcp-config", "--tools", ""])
        .args(["--allowedTools", "mcp__studio"])
        // Nothing from the settings of whoever runs it.
        .args(["--restricted", "--disable-slash-commands", "--no-chrome"])
        .arg("--no-session-persistence")
        .args(["--output-format", "stream-json", "--verbose"]);
    if let Some(model) = painter.model {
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
    Ok(command)
}

fn read_claude_code(event: &Value) -> Option<Event> {
    let text = |value: &Value| value.as_str().unwrap_or("unknown").to_owned();
    match event["type"].as_str()? {
        "system" if event["subtype"] == "init" => {
            let key = text(&event["apiKeySource"]);
            let connected = event["mcp_servers"]
                .as_array()
                .is_some_and(|all| all.iter().any(|s| s["status"] == "connected"));
            Some(if key != "none" {
                Event::Trouble(format!("the harness would use a paid key, from {key}"))
            } else if !connected {
                Event::Trouble("the harness could not reach the studio".to_owned())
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
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_code_is_stopped_before_it_costs_money() {
        let read = |line: &str| Harness::ClaudeCode.read(line);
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
