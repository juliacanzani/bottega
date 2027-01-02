//! The studio's tools over MCP, and the budget of turns.
//!
//! The handler is written out and not generated, so that a call with a wrong
//! name or wrong arguments is answered like any other: it costs a turn and
//! carries the progress reminder (D12, D13).

use std::sync::Arc;
use std::time::Instant;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use bottega_engine::Picture;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    JsonObject, ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler, ServiceExt};
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use tokio::sync::Mutex;

use crate::log::Call;
use crate::passage::Sent;
use crate::performer::Described;
use crate::studio::{Clean, Look, Note, Probe, Studio, Try, Tubes, Wait};
use crate::view::png;

/// How many of the last turns carry a warning.
const WARNED_TURNS: u32 = 3;
/// The tools that cost no turn: the painter thinking (D56, D79).
pub const PREVIEW: &str = "preview";
pub const MIX: &str = "mix";
const NOTE: &str = "note";
pub const CHOOSE: &str = "choose_tubes";

/// Serves the studio on stdin and stdout until the client leaves. Returns the
/// number of turns used.
pub fn serve(studio: Studio, turns: u32) -> Result<u32, Box<dyn std::error::Error + Send + Sync>> {
    let server = Server {
        tools: tools(&studio),
        instructions: studio.performer().instructions(turns, studio.kit()),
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
        let work = self.studio.work();
        if self.finished {
            return refusal(&format!("The {work} is finished. Nothing was changed."));
        }
        if self.out_of_turns(name) {
            return refusal(&format!(
                "All {} turns are used. The {work} stands as it is; nothing was changed. You may \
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
                Ok(Reply::Text(format!("The {} is finished.", studio.work())))
            }
            _ => Err("there is no such tool".to_owned()),
        }
    }

    /// The reminder every result carries.
    fn progress(&self) -> String {
        let (used, turns) = (self.used, self.turns);
        let work = self.studio.work();
        let count = format!("Turn {used} of {turns}.");
        match turns - used {
            _ if self.finished => count,
            0 => format!(
                "{count} That was the last turn. The {work} stands as it is. You may still leave notes."
            ),
            left if left < WARNED_TURNS => format!(
                "{count} Warning: {left} {} left, then the {work} stands as it is. \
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

/// The tools a painter has, in the order it is told of them.
fn tools(studio: &Studio) -> Vec<Tool> {
    let (performer, kit) = (studio.performer(), studio.kit());
    let about = |name| performer.describe(name, kit);
    [
        tool::<Tubes>(CHOOSE, about(CHOOSE)),
        tool::<Sent>("paint", about("paint")),
        tool::<Sent>(PREVIEW, about(PREVIEW)),
        tool::<Clean>("clean", about("clean")),
        tool::<Try>(MIX, about(MIX)),
        tool::<Look>("look", about("look")),
        tool::<Probe>("probe", about("probe")),
        tool::<Wait>("wait", about("wait")),
        tool::<Note>(
            NOTE,
            Some(Described::from(
                "Write down something about the process for the people who run the studio. It is free, \
                 and works even when your turns are used up. Set \
                 tool_problem if the studio or a tool is at fault, lacks something, or kept you \
                 from painting what you meant to."
                    .to_owned(),
            )),
        ),
        tool::<Finish>(
            "finish",
            Some(Described::from(
                "Declare the painting finished. No calls are taken after this.".to_owned(),
            )),
        ),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Takes arguments out of a schema and out of everything in it.
fn leave_out(schema: &mut JsonObject, without: &[&str]) {
    if let Some(serde_json::Value::Object(takes)) = schema.get_mut("properties") {
        takes.retain(|argument, _| !without.contains(&argument.as_str()));
    }
    for part in schema.values_mut() {
        let parts = match part {
            serde_json::Value::Array(parts) => parts.as_mut_slice(),
            part => std::slice::from_mut(part),
        };
        for part in parts.iter_mut().filter_map(|part| part.as_object_mut()) {
            leave_out(part, without);
        }
    }
}

/// A tool, if the performer has a use for it.
fn tool<T: JsonSchema>(name: &'static str, described: Option<Described>) -> Option<Tool> {
    let Described { text, without } = described?;
    // Written out in place, since not every client follows references.
    let mut settings = SchemaSettings::draft2020_12();
    settings.inline_subschemas = true;
    let mut schema = settings.into_generator().into_root_schema_for::<T>();
    let mut schema = std::mem::take(schema.ensure_object());
    leave_out(&mut schema, without);
    Some(Tool::new(name, text, schema))
}
