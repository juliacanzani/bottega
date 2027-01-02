//! The studio: an MCP server holding one painting, which a painter works on
//! through tools inside a fixed budget of turns.
//!
//! [`Studio`] is the painting, its clock and what each tool does.
//! A [`Performer`] runs its marks, and [`serve`] puts it on stdin and stdout and keeps the budget.

mod chance;
mod fill;
mod flat;
mod kit;
mod log;
mod marbling;
mod material;
mod mixes;
mod passage;
mod performer;
mod server;
mod studio;
mod view;

pub use chance::{Random, hash};
pub use kit::Kit;
pub use log::{Call, Log, notes_path};
pub use performer::{Performer, PerformerError, View, light, performer, play};
pub use server::serve;
pub use studio::{OpenError, Studio};
pub use view::{Region, png};
