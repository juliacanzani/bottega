//! A critic looks at a finished run's picture and lists what is wrong with it.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use bottega_engine::Picture;
use bottega_studio::png;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::harness::{Critic, Harness, Role};
use crate::sitting::sit;

/// Longest side of the picture the critic sees, in pixels.
const LONGEST: u32 = 1600;

pub struct Order {
    /// The run's folder.
    pub run: PathBuf,
    pub harness: Harness,
    pub model: Option<String>,
    pub limit: Duration,
    pub instructions: PathBuf,
    pub program: Option<PathBuf>,
}

/// The defect list. What the run's own record holds is not repeated.
#[derive(Serialize)]
struct Critique {
    date: String,
    harness: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    harness_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    model: Option<String>,
    seconds: f64,
    /// The worst first.
    defects: Vec<Defect>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Defect {
    kind: Blame,
    /// The place in words.
    r#where: String,
    /// Left, top, width and height, in percent of the picture.
    #[serde(rename = "box")]
    area: [f64; 4],
    description: String,
}

/// Whether the painter or the studio has to change (D20).
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Blame {
    Craft,
    Tool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Answer {
    defects: Vec<Defect>,
}

/// The form the critic has to answer in.
fn form() -> serde_json::Value {
    json!({
        "type": "object", "additionalProperties": false, "required": ["defects"],
        "properties": { "defects": { "type": "array", "items": {
            "type": "object", "additionalProperties": false,
            "required": ["kind", "where", "box", "description"],
            "properties": {
                "kind": { "enum": ["craft", "tool"] },
                "where": { "type": "string", "description": "The place, in a few words" },
                "box": {
                    "type": "array", "minItems": 4, "maxItems": 4,
                    "items": { "type": "number", "minimum": 0, "maximum": 100 },
                    "description": "The smallest box around it: left, top, width and height, \
                                    in percent of the picture's width and height",
                },
                "description": { "type": "string" },
            },
        } } },
    })
}

pub fn critique(order: &Order) -> Result<()> {
    let record = order.run.join("run.toml");
    let text = fs::read_to_string(&record)
        .with_context(|| format!("{} is not a finished run", order.run.display()))?;
    let record: toml::Table = text.parse()?;
    let prompt = record["prompt"]
        .as_str()
        .context("the run's record has no prompt")?;
    // The picture as the painter left it, under the standard light (D47).
    let picture = png(&open(&order.run.join("painting.png"))?.fit(LONGEST));

    let now = jiff::ZonedDateTime::now();
    let id = now.strftime("%Y-%m-%d-%H%M%S").to_string();
    let critiques = order.run.join("critiques");
    fs::create_dir_all(&critiques)?;
    let folder = fs::canonicalize(critiques)?.join(id);
    fs::create_dir(&folder).with_context(|| format!("cannot create {}", folder.display()))?;
    let instructions = folder.join("instructions.md");
    fs::copy(&order.instructions, &instructions)
        .with_context(|| format!("cannot read {}", order.instructions.display()))?;

    let (command, message) = order.harness.critic(&Critic {
        prompt,
        picture: &picture,
        form: &form(),
        model: order.model.as_deref(),
        instructions: &instructions,
        program: order.program.as_ref(),
    });
    let started = Instant::now();
    let sitting = sit(
        order.harness,
        Role::Critic,
        command,
        Some(message),
        order.limit,
        &folder,
    )?;
    let seconds = (started.elapsed().as_secs_f64() * 10.0).round() / 10.0;
    if let Some(trouble) = sitting.trouble {
        bail!("no critique: {trouble}; see {}", folder.display());
    }
    let answer = sitting
        .answer
        .with_context(|| format!("the critic gave no list; see {}", folder.display()))?;
    let Answer { defects } = serde_json::from_value(answer)
        .with_context(|| format!("the critic's list is malformed; see {}", folder.display()))?;

    let critique = Critique {
        date: now.timestamp().strftime("%Y-%m-%dT%H:%M:%SZ").to_string(),
        harness: order.harness.name(),
        harness_version: sitting.version,
        model: sitting.model,
        seconds,
        defects,
    };
    let file = folder.join("critique.toml");
    fs::write(&file, toml::to_string(&critique)?)?;
    for (number, defect) in critique.defects.iter().enumerate() {
        let kind = match defect.kind {
            Blame::Craft => "craft",
            Blame::Tool => "tool",
        };
        println!(
            "{}. [{kind}] {}: {}",
            number + 1,
            defect.r#where,
            defect.description
        );
    }
    println!("{}", file.display());
    Ok(())
}

/// Reads a picture this program wrote, which holds 8-bit RGB.
fn open(file: &Path) -> Result<Picture> {
    let what = || format!("cannot read {}", file.display());
    let data = std::io::BufReader::new(fs::File::open(file).with_context(what)?);
    let mut reader = ::png::Decoder::new(data).read_info().with_context(what)?;
    let mut rgb = vec![0; reader.output_buffer_size().with_context(what)?];
    let info = reader.next_frame(&mut rgb).with_context(what)?;
    if (info.color_type, info.bit_depth) != (::png::ColorType::Rgb, ::png::BitDepth::Eight) {
        bail!("{} is not a picture of ours", file.display());
    }
    Ok(Picture {
        width: info.width,
        height: info.height,
        rgba: rgb
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|&[r, g, b]| [r, g, b, 255])
            .collect(),
    })
}
