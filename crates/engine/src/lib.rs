//! Performs a painting file into a picture.
//!
//! [`perform`] runs the marks over a grid of cells and leaves a [`Canvas`];
//! [`Renderer`] lights that canvas into pixels. The crate touches no files and
//! no network: configs come in as text, pixels go out as bytes.

mod brush;
mod bundle;
mod canvas;
mod config;
mod contact;
mod force;
mod graphite;
mod level;
mod marbling;
mod noise;
mod optics;
mod perform;
mod picture;
mod render;
mod support;

pub use brush::{Brushes, Held, Shares, full_load, same};
pub use canvas::Canvas;
pub use config::{
    ConfigError, Film, Kind, Layers, Library, Light, Medium, Model, Pigment, Shape, Surface, Tool,
    to_bytes,
};
pub use contact::{contact_length, track_width};
pub use graphite::Pencil;
pub use marbling::{Bath, Marbling};
pub use perform::{PerformError, Performance, grid, laid_along, perform};
pub use picture::{Area, Picture};
pub use render::{RenderError, Renderer};

/// Name of the light every run is seen under.
pub const STANDARD_LIGHT: &str = "standard";

/// Version of the engine. It names the code and the shipped configs together:
/// a change to either that alters a picture needs a new minor version (D52).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
