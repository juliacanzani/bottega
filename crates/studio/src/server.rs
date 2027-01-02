//! The studio's tools over MCP, and the budget of turns.
//!
//! The handler is written out and not generated, so that a call with a wrong
//! name or wrong arguments is answered like any other: it costs a turn and
//! carries the progress reminder (D12, D13).

use std::sync::Arc;
use std::time::Instant;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use bottega_engine::{Library, Picture, Shape, full_load, track_width};
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    JsonObject, ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler, ServiceExt};
use schemars::generate::SchemaSettings;
use schemars::transform::{RecursiveTransform, Transform};
use schemars::{JsonSchema, Schema};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use tokio::sync::Mutex;

use crate::kit::numbered;
use crate::log::Call;
use crate::passage::{Sent, names};
use crate::studio::{Clean, Look, Note, Probe, Studio, Try, Tubes, Wait};
use crate::view::png;

/// How many of the last turns carry a warning.
const WARNED_TURNS: u32 = 3;
/// Pressure that painters are told is the lightest touch.
const LIGHTEST: f64 = 0.01;
/// The tools that cost no turn: the painter thinking (D56, D79).
const PREVIEW: &str = "preview";
const MIX: &str = "mix";
const NOTE: &str = "note";
const CHOOSE: &str = "choose_tubes";

/// Serves the studio on stdin and stdout until the client leaves. Returns the
/// number of turns used.
pub fn serve(studio: Studio, turns: u32) -> Result<u32, Box<dyn std::error::Error + Send + Sync>> {
    let server = Server {
        tools: tools(&studio),
        instructions: instructions(&studio, turns),
        session: Arc::new(Mutex::new(Session {
            studio,
            turns,
            used: 0,
            finished: false,
        })),
    };
    let session = server.session.clone();
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(async {
            let running = server.serve(rmcp::transport::stdio()).await?;
            running.waiting().await?;
            Ok(session.lock().await.used)
        })
}

struct Server {
    tools: Vec<Tool>,
    instructions: String,
    /// Calls wait for one another, in the order they came.
    session: Arc<Mutex<Session>>,
}

struct Session {
    studio: Studio,
    /// The limit.
    turns: u32,
    used: u32,
    finished: bool,
}

/// What a tool answers with.
enum Reply {
    Text(String),
    Picture(Picture, String),
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Finish {}

impl Session {
    /// Answers one call and logs it.
    fn call(&mut self, name: &str, arguments: JsonObject) -> CallToolResult {
        let started = Instant::now();
        let refused = self.finished || self.out_of_turns(name);
        let tubes = arguments.get("tubes").cloned();
        let result = self.answer(name, arguments);
        let failed = result.is_error == Some(true);
        let named = self.studio.named();
        let mixes = (name == "paint" && !failed && !named.is_empty()).then(|| named.clone());
        self.studio.log(&Call {
            turn: self.used,
            tool: name.to_owned(),
            refused,
            failed,
            seconds: started.elapsed().as_secs_f64(),
            mixes,
            tubes: tubes
                .filter(|_| name == CHOOSE && !failed)
                .and_then(|tubes| serde_json::from_value(tubes).ok()),
        });
        result
    }

    /// Notes are taken until the painting is finished, and nothing else once the
    /// turns are used.
    fn out_of_turns(&self, name: &str) -> bool {
        self.used >= self.turns && name != NOTE
    }

    /// Any call but a preview, a look at mixes or a note costs one turn,
    /// whatever comes of it, until none are left (D13, D56, D79, D88).
    fn answer(&mut self, name: &str, arguments: JsonObject) -> CallToolResult {
        if self.finished {
            return refusal("The painting is finished. Nothing was changed.");
        }
        if self.out_of_turns(name) {
            return refusal(&format!(
                "All {} turns are used. The painting stands as it is; nothing was changed. You may \
                 still leave notes.",
                self.turns
            ));
        }
        let free = [PREVIEW, MIX, NOTE].contains(&name);
        self.used += u32::from(!free);
        let (mut content, failed) = match self.run(name, arguments) {
            Ok(Reply::Text(text)) => (vec![ContentBlock::text(text)], false),
            Ok(Reply::Picture(picture, caption)) => {
                let data = BASE64_STANDARD.encode(png(&picture));
                let image = ContentBlock::image(data, "image/png");
                (vec![image, ContentBlock::text(caption)], false)
            }
            Err(problem) => {
                let missing = if [PREVIEW, MIX, "look"].contains(&name) {
                    " There is no picture."
                } else {
                    ""
                };
                let text = format!("{name} did nothing: {problem}.{missing}");
                (vec![ContentBlock::text(text)], true)
            }
        };
        let progress = self.progress();
        content.push(ContentBlock::text(if free {
            format!("This was free. {progress}")
        } else {
            progress
        }));
        if failed {
            CallToolResult::error(content)
        } else {
            CallToolResult::success(content)
        }
    }

    fn run(&mut self, name: &str, arguments: JsonObject) -> Result<Reply, String> {
        let studio = &mut self.studio;
        let picture = |(picture, caption)| Reply::Picture(picture, caption);
        match name {
            "paint" => studio.paint(read(arguments)?).map(Reply::Text),
            PREVIEW => studio.preview(read(arguments)?).map(picture),
            MIX => studio.mix(read(arguments)?).map(picture),
            "look" => studio.look(&read(arguments)?).map(picture),
            "probe" => studio.probe(&read(arguments)?).map(Reply::Text),
            CHOOSE => studio.choose_tubes(&read(arguments)?).map(Reply::Text),
            "clean" => studio.clean(&read(arguments)?).map(Reply::Text),
            "wait" => studio.wait(&read(arguments)?).map(Reply::Text),
            NOTE => studio.note(&read(arguments)?, self.used).map(Reply::Text),
            "finish" => {
                let Finish {} = read(arguments)?;
                self.finished = true;
                Ok(Reply::Text("The painting is finished.".to_owned()))
            }
            _ => Err("there is no such tool".to_owned()),
        }
    }

    /// The reminder every result carries.
    fn progress(&self) -> String {
        let (used, turns) = (self.used, self.turns);
        let count = format!("Turn {used} of {turns}.");
        match turns - used {
            _ if self.finished => count,
            0 => format!(
                "{count} That was the last turn. The painting stands as it is. You may still leave notes."
            ),
            left if left < WARNED_TURNS => format!(
                "{count} Warning: {left} {} left, then the painting stands as it is. \
                 You may finish at any time.",
                if left == 1 { "turn" } else { "turns" }
            ),
            _ => format!("{count} You may finish at any time."),
        }
    }
}

fn refusal(text: &str) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(text)])
}

fn read<T: DeserializeOwned>(arguments: JsonObject) -> Result<T, String> {
    serde_json::from_value(arguments.into()).map_err(|e| e.to_string())
}

impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                "bottega-studio",
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(self.instructions.clone())
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(self.tools.clone()))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let mut session = self.session.lock().await;
        let arguments = request.arguments.unwrap_or_default();
        Ok(session.call(&request.name, arguments).into())
    }
}

fn instructions(studio: &Studio, turns: u32) -> String {
    let header = studio.header();
    if studio.is_animated() {
        let (name, guide) = if studio.is_diffraction() {
            (
                "diffraction",
                "The edges of every loaded stroke emit waves. Pressure sets how far apart the edges are. A dab emits concentric rings. Waves can reinforce or cancel. An empty brush delays earlier sources where it crosses them. Wait two minutes before repeating a stroke to oppose it.",
            )
        } else {
            (
                "plasma",
                "Each stroke drives a current in its direction. A dab makes a vortex. Loaded brushes emit particles, and clean empty ones steer them. More pressure gives stronger, wider streams. Light adds at crossings. Later marks can bend earlier streams.",
            )
        };
        return format!(
            "A {name} field {:.0} x {:.0} mm. Places are in millimeters from the top left. \
             {guide} Nothing dries or covers. There is no undo. You have {turns} turns. Every call costs one \
             except preview, mix and note, which are free. You may finish at any time.{}",
            header.width * 1e3,
            header.height * 1e3,
            if studio.kit().is_some() {
                " Choose your tubes before you preview or paint."
            } else {
                ""
            },
        );
    }
    format!(
        "A painting studio with simulated {} paint on a {:.0} x {:.0} mm {}. Places are in \
         millimeters from the top left corner. Paint stays once it is down: there is no undo. \
         You have {turns} turns. Every call to a tool is one, except preview, mix and note, which are free. \
         You may finish at any time.{}",
        header.medium,
        header.width * 1e3,
        header.height * 1e3,
        header.support,
        match studio.kit() {
            Some(_) => " Choose your tubes of paint before you preview or paint.",
            None => {
                " Paint does not dry: each group of strokes covers what is beneath it, or blends \
                 with it if you say so."
            }
        },
    )
}

fn tools(studio: &Studio) -> Vec<Tool> {
    let (header, library, kit) = (studio.header(), studio.library(), studio.kit());
    let animated = studio.is_animated();
    let diffraction = studio.is_diffraction();
    let brushes: Vec<String> = library
        .tools
        .iter()
        .filter_map(|(name, tool)| {
            let name = match kit {
                Some(kit) => numbered(name, *kit.brushes.get(name)?),
                None => name.clone(),
            };
            if animated {
                return Some(format!(
                    "{name} ({:.1} mm, {:.0} microliters per full load)",
                    tool.width * 1e3,
                    full_load(tool) * 1e9,
                ));
            }
            Some(format!(
                "{name} ({}, {} mm wide pressed fully, {:.1} mm at the lightest touch; a load \
                 of {:.0} microliters starts a stroke about 0.1 mm thick)",
                match tool.shape {
                    _ if tool.stirs > 0.0 =>
                        "soft and round, for blending without paint of its own",
                    Shape::Round => "round",
                    Shape::Flat => "flat",
                },
                tool.width * 1e3,
                track_width(tool, LIGHTEST) * 1e3,
                full_load(tool) * 1e9,
            ))
        })
        .collect();
    let dirty = if kit.is_some() {
        " Name one brush by its number, such as \"round-hog 2\". Brushes stay dirty: a new \
         color on a used brush is tinted by what is left of the old one, until it is used up \
         or the brush is cleaned. Results say what is on each brush."
    } else {
        ""
    };
    let behavior = if diffraction {
        "Load sets the strength of the wave. Leave out blend."
    } else if animated {
        "Load determines how many particles a stroke emits. Leave out blend."
    } else {
        "The paint thins as the brush empties."
    };
    let passage = format!(
        "The canvas is {:.0} x {:.0} mm. Tools: {}. Pigments: {}. {behavior}{dirty}",
        header.width * 1e3,
        header.height * 1e3,
        brushes.join(", "),
        match kit {
            Some(_) => format!("the tubes you took with {CHOOSE}, and {}", liquids(library)),
            None => names(&library.pigments),
        },
    );
    let mut sent = schema::<Sent>();
    if animated {
        RecursiveTransform(|schema: &mut Schema| animation_fields(schema, diffraction))
            .transform(&mut sent);
    }
    let sent = std::mem::take(sent.ensure_object());
    let mut tools = vec![
        Tool::new(
            "paint",
            format!(
                "Paint a passage: any number of strokes, in order. It cannot be undone. If any \
                 stroke is invalid, none are painted. {passage}"
            ),
            sent.clone(),
        ),
        Tool::new(
            PREVIEW,
            if animated {
                "See the field with the draft added at phase 0. Takes the same passage as paint. Free."
            } else {
                "See the canvas in flat colors with a draft passage on top, without painting \
                 it: a quick way to check that shapes and edges land where you mean them to. It is free \
                 and costs no turn. Takes the same passage as paint."
            },
            sent,
        ),
        tool::<Try>(
            MIX,
            if animated {
                "See the mean light of each mix at three intensities. Free."
            } else {
                "See mixes before you paint with them: each thick, and as a thin film over the bare \
                 canvas and over black, with its colors in numbers. Costs no turn and keeps nothing."
            }.to_owned(),
        ),
        tool::<Look>(
            "look",
            if animated {
                "See the field at a phase from 0 to 1, or a part of it up close. Grays and squint work here too.".to_owned()
            } else { format!(
                "See the painting as it stands, with the relief of its paint, or a part of it \
                 up close. It can be shown in grays, or blurred as by squinting. Lights: {}.",
                names(&library.lights)
            ) },
        ),
        tool::<Probe>(
            "probe",
            if diffraction {
                "Measure coverage by bright fringes and mean color at phase 0."
            } else if animated {
                "Measure coverage by bright trails and mean color at phase 0."
            } else {
                "Measure the paint in a region: thickness, cover, color and how wet it is."
            }.to_owned(),
        ),
        tool::<Wait>(
            "wait",
            if diffraction {
                "Delay future sources by one quarter turn per minute. Two minutes gives an opposite phase."
            } else if animated {
                "Offset the timing of future emissions. One minute shifts them by a quarter cycle."
            } else if header.constraints {
                "Let time pass on the paint clock, so that paint dries. Painting itself takes no \
                 time. Paint as thick as a full brush lays it blends fully for about a day and \
                 can be painted over cleanly after two; half as thick, in about two thirds of \
                 that time. Name brushes in clean to have them cleaned in the meantime, in the \
                 same turn."
            } else {
                "Let time pass on the paint clock. Paint does not dry here, so it changes nothing."
            }
            .to_owned(),
        ),
        tool::<Note>(
            NOTE,
            "Write down something about the process for the people who run the studio. It is free, \
             and works even when your turns are used up. Set \
             tool_problem if the studio or a tool is at fault, lacks something, or kept you \
             from painting what you meant to."
                .to_owned(),
        ),
        tool::<Finish>(
            "finish",
            "Declare the painting finished. No calls are taken after this.".to_owned(),
        ),
    ];
    if let Some(kit) = kit {
        tools.insert(
            0,
            tool::<Tubes>(
                CHOOSE,
                format!(
                    "Choose the tubes of paint you will work with, before you preview or paint. \
                     There are {}. You may have {} in all, white included, and mix every color \
                     from them; they do not run out. While you have room, calling this again adds \
                     more. A tube cannot be given back. To thin paint you always have {}, which is not \
                     a tube.",
                    kit.tubes.join(", "),
                    kit.most_tubes,
                    liquids(library)
                ),
            ),
        );
        tools.insert(
            3,
            tool::<Clean>(
                "clean",
                "Clean brushes, as many as you name in one call, so that the next color on them \
                 is pure."
                    .to_owned(),
            ),
        );
    }
    for tool in &mut tools {
        let omit = match tool.name.as_ref() {
            "wait" if kit.is_none() => "clean",
            "look" if animated => "light",
            "look" => "phase",
            _ => continue,
        };
        if let Some(serde_json::Value::Object(takes)) =
            Arc::make_mut(&mut tool.input_schema).get_mut("properties")
        {
            takes.remove(omit);
        }
    }
    tools
}

/// Paint and preview take the same groups in all media. Only the guidance
/// for the paths and the availability of oil blending change.
fn animation_fields(schema: &mut Schema, diffraction: bool) {
    let Some(serde_json::Value::Object(fields)) = schema.get_mut("properties") else {
        return;
    };
    fields.remove("blend");
    for (name, description) in [
        (
            "passage",
            if diffraction {
                "Groups of strokes. Their waves interfere on one screen."
            } else {
                "Groups of strokes. All of them drive the same current."
            },
        ),
        (
            "pigments",
            if diffraction {
                "Pigments or named mixes and their parts. Leave out pigments and load to use the brush as it is. A clean, empty brush delays waves along the path."
            } else {
                "Pigments or named mixes and their parts. Leave out both pigments and load to use the brush as it is. An empty brush steers nearby particles."
            },
        ),
        ("load", "Charge added before each stroke, in microliters."),
        (
            "area",
            "Polygon of at least three [x, y] corners in millimeters around the fill. The stroke paths stay inside. Light can travel beyond them.",
        ),
        (
            "spacing",
            "Distance between neighboring strokes in millimeters.",
        ),
        (
            "points",
            if diffraction {
                "Ordered [x, y] points in millimeters from the top left. Both edges of the smooth path emit light. Repeat a point for a corner. One point makes a pinhole."
            } else {
                "Ordered [x, y] points in millimeters from the top left. The current follows this smooth path. Repeat a point for a corner. A single point makes a vortex."
            },
        ),
        (
            "circles",
            "Optional diameter in millimeters of overlapping circles along the path.",
        ),
    ] {
        if let Some(field) = fields.get_mut(name) {
            field["description"] = description.into();
        }
    }
}

/// What thins paint, which every painter has.
fn liquids(library: &Library) -> String {
    let all = library.pigments.iter().filter(|(_, p)| p.is_liquid());
    all.map(|(name, _)| name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

fn schema<T: JsonSchema>() -> Schema {
    // Written out in place, since not every client follows references.
    let mut settings = SchemaSettings::draft2020_12();
    settings.inline_subschemas = true;
    settings.into_generator().into_root_schema_for::<T>()
}

fn tool<T: JsonSchema>(name: &'static str, description: String) -> Tool {
    let input = std::mem::take(schema::<T>().ensure_object());
    Tool::new(name, description, input)
}
