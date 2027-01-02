//! Performs a painting file into a picture.
//!
//! In oil, [`perform`] leaves a [`Canvas`] and [`Renderer`] lights it. [`Animation`]
//! traces plasma particles or propagates waves. The crate touches no files and
//! no network: configs come in as text, pixels go out as bytes.

mod animation;
mod brush;
mod bundle;
mod canvas;
mod config;
mod contact;
mod force;
mod level;
mod noise;
mod optics;
mod particles;
mod perform;
mod picture;
mod render;
mod support;
mod waves;

pub use animation::Animation;
pub use brush::{Brushes, Held, Shares, full_load, same};
pub use canvas::Canvas;
pub use config::{
    ConfigError, Diffraction, Film, Kind, Library, Light, Medium, Model, Oil, Pigment, Plasma,
    Shape, Surface, Tool, to_bytes,
};
pub use contact::{contact_length, track_width};
pub use particles::Particles;
pub use perform::{PerformError, Performance, grid, laid_along, perform};
pub use picture::{Area, Picture};
pub use render::{RenderError, Renderer};
pub use waves::Waves;

/// Name of the light every run is seen under.
pub const STANDARD_LIGHT: &str = "standard";

/// Version of the engine. It names the code and the shipped configs together:
/// a change to either that alters a picture needs a new minor version (D52).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
