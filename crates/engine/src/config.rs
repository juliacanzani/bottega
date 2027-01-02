//! Tools, media, pigments, surfaces and lights, read from TOML.

use std::collections::BTreeMap;

use serde::{Deserialize, de::DeserializeOwned};

use crate::canvas::SOFTENS;
use crate::contact::LANES;
use crate::graphite::Pencil;
use crate::optics::{Band, Optics, linear_to_srgb, srgb_to_linear};

/// Outline of a tool where it touches.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Shape {
    #[default]
    Round,
    /// A narrow rectangle, held across the direction of travel unless a mark says otherwise.
    Flat,
}

/// How material is applied. Owns contact and force.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tool {
    #[serde(default)]
    pub shape: Shape,
    /// Width of the track at full pressure, in meters.
    pub width: f64,
    /// Width of the track at the lightest touch, as a fraction of `width`.
    pub light_touch: f64,
    /// Part of the way from the sides to the middle over which the contact fades
    /// out, from crisp near 0 to fully soft at 1.
    pub edge: f64,
    /// How many groups of hairs touch and hold paint as one, up to 32.
    pub bundles: usize,
    /// Pressure below which the shortest hairs no longer touch.
    pub reach: f64,
    /// How much the tips of the hairs differ in length, as a fraction of half the
    /// contact.
    pub ragged: f64,
    /// How much bundles differ in the paint they hold and how fast they give it
    /// up, as a fraction.
    pub uneven: f64,
    /// Distance between the grooves the hairs leave, in meters.
    pub groove_spacing: f64,
    /// Depth of the grooves, as a fraction of the paint's thickness.
    pub groove_depth: f64,
    /// Distance over which the tool gives up 63% of its paint at full
    /// pressure, in meters.
    pub release_length: f64,
    /// Thickness of paint that hides 63% of the relief it is laid over, in
    /// meters. The hairs press paint into valleys and wipe it off ridges.
    pub hiding_thickness: f64,
    /// Wet paint the tool lifts where it touches once at full pressure, in
    /// meters of thickness.
    pub lift: f64,
    /// Distance over which the hairs let go of 63% of the paint they lifted, in
    /// meters.
    pub carry_length: f64,
    /// How strongly the hairs stir all the wet paint beneath, as a soft brush
    /// does, in place of lifting some and laying it on top. A pass at full
    /// pressure leaves e^-stirs of the paint where it was. 0 for a brush that
    /// lifts.
    #[serde(default)]
    pub stirs: f64,
    /// How strongly the hairs push along wet paint that stands higher than the rest
    /// beneath them. A pass at full pressure leaves e^-pushes of that height. 0 for
    /// a tool that pushes nothing.
    #[serde(default)]
    pub pushes: f64,
    /// Width of one hair, in meters. Finer hairs have more surface between them, and
    /// so soak up more paint.
    pub hair_width: f64,
    /// Length of the hairs, in meters. Long hairs bend sooner, and so press less.
    pub hair_length: f64,
    /// Old paint that stays when the tool is given another color, as a fraction
    /// of a full load.
    pub remnant: f64,
}

/// What the material is. Will own flow, wicking and setting.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Medium {
    pub default_surface: String,
    /// Width and height of a new picture, in meters.
    pub sheet: [f64; 2],
    /// Side of one cell of a new picture, in meters.
    pub cell: f64,
    /// Of the binder, which sets how much light the surface mirrors.
    pub refractive_index: f32,
    /// Of the paint surface below the size of a cell, 0 to 1.
    pub roughness: f32,
    /// Time until a layer 100 µm thick is dry to the touch, in seconds. 0 for a medium
    /// that is never wet, and needs none of what follows.
    #[serde(default)]
    pub touch_dry: f32,
    /// How that time grows with thickness, as a power of it.
    #[serde(default)]
    pub drying_power: f32,
    /// Share of that time for which paint stays fully wet.
    #[serde(default)]
    pub open: f32,
    /// Share of that time after which no brush can lift it.
    #[serde(default)]
    pub set: f32,
    /// How strongly the surface of the wet paint pulls itself flat, in newtons per meter.
    #[serde(default)]
    pub surface_tension: f32,
}

impl Medium {
    /// Whether nothing in it is ever wet, as in a drawing.
    pub fn is_dry(&self) -> bool {
        self.touch_dry <= 0.0
    }

    /// How wet paint still is, from 1 to 0, by its age in seconds and its
    /// thickness in meters.
    pub(crate) fn wetness(&self, age: f32, thickness: f32) -> f32 {
        if self.is_dry() {
            return 0.0;
        }
        let dry = self.touch_dry * (thickness / 1.0e-4).powf(self.drying_power);
        ((self.set - age / dry) / (self.set - self.open)).clamp(0.0, 1.0)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pigment {
    /// Color of a layer too thick to see through.
    pub masstone: Color,
    /// How strongly a layer scatters red, green and blue light, per meter of
    /// thickness.
    pub scattering: Band,
    /// Pull that the paint bears before it flows, as it comes from the tube, in
    /// pascals. Stiff paint holds its brush marks, soft paint sinks level. 0 is a
    /// liquid, which holds nothing and thins the paint it is mixed into.
    pub yield_stress: f32,
}

impl Pigment {
    /// Whether it thins paint, as oil does, and is no paint itself.
    pub fn is_liquid(&self) -> bool {
        self.yield_stress == 0.0
    }

    pub(crate) fn optics(&self) -> Optics {
        Optics::from_masstone(self.masstone.linear, self.scattering)
    }
}

/// What receives the material: a weave, a tooth, or both.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Surface {
    pub color: Color,
    /// Height of the weave from valley to crown, in meters. 0 if it is not woven, and
    /// needs none of the next three.
    #[serde(default)]
    pub relief: f64,
    /// Threads per meter across the picture.
    #[serde(default)]
    pub warp: f64,
    /// Threads per meter down the picture.
    #[serde(default)]
    pub weft: f64,
    /// How far threads wander and vary, 0 for a machine-perfect weave.
    #[serde(default)]
    pub irregularity: f64,
    /// Height of the tooth of paper, as a standard deviation in meters.
    #[serde(default)]
    pub tooth: f64,
    /// Size of its broadest bumps, in meters.
    #[serde(default)]
    pub grain: f64,
    /// The ribs of laid paper, if it is that.
    pub laid: Option<Laid>,
    /// How deep a pressure squeezes it, in meters for each pascal. 0 if it does not
    /// give.
    #[serde(default)]
    pub gives: f64,
    /// Pressure at which half of the squeeze stays, in pascals.
    #[serde(default)]
    pub yields: f64,
    /// How far it springs back at most once let go, in meters, and the pressure that takes
    /// it 63% of the way there, in pascals. 0 if nothing is known of it.
    #[serde(default)]
    pub springs: f64,
    #[serde(default)]
    pub stiff: f64,
    /// Whether it mirrors no light where it is bare. Otherwise it mirrors as the medium
    /// does.
    #[serde(default)]
    pub matte: bool,
}

/// The ribs that the wires of the mold leave in laid paper: many fine ones across the sheet,
/// and a few down it, where the wires were tied.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Laid {
    /// Ribs to a meter down the sheet.
    pub ribs: f64,
    /// Their height from valley to crown, in meters.
    pub high: f64,
    /// Distance between the ribs that go down the sheet, in meters.
    pub chains: f64,
}

impl Surface {
    /// How far it gives way at most and how stiff it is, if that is known.
    pub(crate) fn spring(&self) -> Option<(f64, f64)> {
        (self.springs > 0.0).then_some((self.springs, self.stiff))
    }

    /// Depth that stays after a squeeze. Paper has no sharp line between springing back
    /// and staying dented.
    pub(crate) fn dent(&self, pressure: f64) -> f64 {
        if self.gives <= 0.0 {
            return 0.0;
        }
        self.gives * pressure * pressure / (pressure + self.yields)
    }
}

/// What the finished surface is seen under: one distant light, and light from
/// everywhere. Not part of the painting.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Light {
    /// Where the light comes from, in degrees clockwise from the top of the
    /// picture.
    pub azimuth: f32,
    /// Its height above the picture's surface, in degrees.
    pub elevation: f32,
    /// Share of the light that comes from everywhere, 0 to 1.
    pub ambient: f32,
    /// How far the lamp is from the middle of the picture, in lengths of its longer side.
    /// 0 if it is so far that it shines on all of it at one angle.
    #[serde(default)]
    pub distance: f32,
    /// How bright the picture is taken. 1 shows flat paint in its own color, and less
    /// leaves room for what shines brighter than white paper.
    #[serde(default = "one")]
    pub exposure: f32,
    /// Whether it is meant for drawings only.
    #[serde(default)]
    pub drawings: bool,
}

fn one() -> f32 {
    1.0
}

/// A color written as `#rrggbb` in sRGB and held as linear reflectance.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(try_from = "String")]
pub struct Color {
    pub srgb: [u8; 3],
    pub linear: Band,
}

impl TryFrom<String> for Color {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        let digits = text
            .strip_prefix('#')
            .filter(|d| d.len() == 6 && d.bytes().all(|b| b.is_ascii_hexdigit()))
            .ok_or_else(|| format!("{text} is not a color like #c8a050"))?;
        let value = u32::from_str_radix(digits, 16).expect("six hex digits");
        let [_, r, g, b] = value.to_be_bytes();
        Ok(Self {
            srgb: [r, g, b],
            linear: [r, g, b].map(|v| srgb_to_linear(f32::from(v) / 255.0)),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Tool,
    Pencil,
    Medium,
    Pigment,
    Surface,
    Light,
}

/// Every config the engine may be asked for, by name.
#[derive(Debug, Clone, Default)]
pub struct Library {
    /// Brushes.
    pub tools: BTreeMap<String, Tool>,
    pub pencils: BTreeMap<String, Pencil>,
    pub media: BTreeMap<String, Medium>,
    pub pigments: BTreeMap<String, Pigment>,
    pub surfaces: BTreeMap<String, Surface>,
    pub lights: BTreeMap<String, Light>,
}

#[derive(Debug, thiserror::Error)]
#[error("config {name}: {problem}")]
pub struct ConfigError {
    pub name: String,
    pub problem: String,
}

/// How a mixture takes in and scatters light: per meter, or in all if it is as much of it as
/// there is somewhere.
#[derive(Debug, Clone, Copy, Default)]
pub struct Film(pub(crate) Optics);

impl Film {
    /// Mixes in as much of another as this many times it.
    pub fn add(&mut self, other: &Self, times: f32) {
        self.0.add(&other.0, times);
    }

    /// Linear color of a layer, its thickness in meters, over a backing.
    pub fn over(&self, thickness: f32, backing: Band) -> Band {
        let mut layer = Optics::default();
        layer.add(&self.0, thickness);
        layer.over(backing)
    }
}

impl Library {
    /// Color in sRGB of a thick layer of a mixture, given pigments and their
    /// parts. Pigments the library does not hold are left out.
    pub fn mixture_color(&self, pigments: &[(String, f64)]) -> [u8; 3] {
        // A meter thick, which hides any backing.
        self.film_color(pigments, 1.0, [0; 3])
    }

    /// Color in sRGB of a layer of a mixture, its thickness in meters, over a
    /// backing of another color. Pigments the library does not hold are left
    /// out.
    pub fn film_color(
        &self,
        pigments: &[(String, f64)],
        thickness: f64,
        backing: [u8; 3],
    ) -> [u8; 3] {
        let backing = backing.map(|v| srgb_to_linear(f32::from(v) / 255.0));
        to_bytes(self.film(pigments).over(thickness as f32, backing))
    }

    /// The pull that a mixture can bear before it flows, in pascals, given pigments and
    /// their parts. Pigments the library does not hold are left out.
    pub fn stiffness(&self, pigments: &[(String, f64)]) -> f64 {
        let (mut all, mut stiff, mut sum) = (0.0, 0.0, 0.0);
        for (name, part) in pigments {
            let Some(pigment) = self.pigments.get(name) else {
                continue;
            };
            all += part;
            if !pigment.is_liquid() {
                stiff += part;
                sum += part * f64::from(pigment.yield_stress).ln();
            }
        }
        if stiff <= 0.0 {
            return 0.0;
        }
        (sum / stiff).exp() * (stiff / all).powf(f64::from(SOFTENS))
    }

    /// A mixture, given pigments and their parts, ready to be laid at any thickness.
    /// Pigments the library does not hold are left out.
    pub fn film(&self, pigments: &[(String, f64)]) -> Film {
        let parts: f64 = pigments.iter().map(|(_, parts)| parts).sum();
        let mut mixture = Optics::default();
        for (name, part) in pigments {
            if let Some(pigment) = self.pigments.get(name) {
                mixture.add(&pigment.optics(), (part / parts) as f32);
            }
        }
        Film(mixture)
    }

    /// Reads one config and adds it under `name`.
    pub fn add(&mut self, kind: Kind, name: &str, toml: &str) -> Result<(), ConfigError> {
        let name = name.to_owned();
        match kind {
            Kind::Tool => {
                let tool: Tool = read(&name, toml)?;
                check(&name, "width", tool.width > 0.0)?;
                check(&name, "light_touch", within_one(tool.light_touch))?;
                check(&name, "edge", tool.edge > 0.0 && tool.edge <= 1.0)?;
                check(&name, "bundles", (1..=LANES).contains(&tool.bundles))?;
                check(&name, "reach", (0.0..1.0).contains(&tool.reach))?;
                check(&name, "ragged", (0.0..1.0).contains(&tool.ragged))?;
                check(&name, "uneven", (0.0..1.0).contains(&tool.uneven))?;
                check(&name, "lift", tool.lift >= 0.0)?;
                check(&name, "carry_length", tool.carry_length > 0.0)?;
                check(&name, "groove_spacing", tool.groove_spacing > 0.0)?;
                check(&name, "groove_depth", within_one(tool.groove_depth))?;
                check(&name, "release_length", tool.release_length > 0.0)?;
                check(&name, "hiding_thickness", tool.hiding_thickness > 0.0)?;
                check(&name, "hair_width", tool.hair_width > 0.0)?;
                check(&name, "hair_length", tool.hair_length > 0.0)?;
                check(&name, "pushes", tool.pushes >= 0.0)?;
                check(&name, "remnant", within_one(tool.remnant))?;
                self.tools.insert(name, tool);
            }
            Kind::Pencil => {
                let pencil: Pencil = read(&name, toml)?;
                check(&name, "hardness", pencil.hardness > 0.0)?;
                check(&name, "point", pencil.point > 0.0)?;
                check(&name, "core", pencil.core >= 0.0)?;
                // A pencil or a crayon, and not both.
                check(&name, "edge", pencil.edge >= 0.0)?;
                check(&name, "edge", (pencil.core > 0.0) != (pencil.edge > 0.0))?;
                check(&name, "lead", pencil.lead.holds())?;
                self.pencils.insert(name, pencil);
            }
            Kind::Medium => {
                let medium: Medium = read(&name, toml)?;
                check(&name, "refractive_index", medium.refractive_index >= 1.0)?;
                check(&name, "roughness", within_one(f64::from(medium.roughness)))?;
                check(&name, "surface_tension", medium.surface_tension >= 0.0)?;
                self.media.insert(name, medium);
            }
            Kind::Pigment => {
                let pigment: Pigment = read(&name, toml)?;
                check(
                    &name,
                    "scattering",
                    pigment.scattering.iter().all(|s| *s > 0.0),
                )?;
                check(&name, "yield_stress", pigment.yield_stress >= 0.0)?;
                self.pigments.insert(name, pigment);
            }
            Kind::Surface => {
                let surface: Surface = read(&name, toml)?;
                check(&name, "relief", surface.relief >= 0.0)?;
                let woven = surface.relief > 0.0;
                check(&name, "warp", surface.warp > 0.0 || !woven)?;
                check(&name, "weft", surface.weft > 0.0 || !woven)?;
                check(&name, "tooth", surface.tooth >= 0.0)?;
                check(&name, "grain", surface.grain > 0.0 || surface.tooth == 0.0)?;
                if let Some(laid) = &surface.laid {
                    check(&name, "laid.ribs", laid.ribs > 0.0)?;
                    check(&name, "laid.high", laid.high >= 0.0)?;
                    check(&name, "laid.chains", laid.chains > 0.0)?;
                }
                check(&name, "gives", surface.gives >= 0.0)?;
                check(&name, "springs", surface.springs >= 0.0)?;
                check(
                    &name,
                    "stiff",
                    surface.stiff > 0.0 || surface.springs == 0.0,
                )?;
                check(
                    &name,
                    "yields",
                    surface.yields > 0.0 || surface.gives == 0.0,
                )?;
                check(&name, "irregularity", within_one(surface.irregularity))?;
                self.surfaces.insert(name, surface);
            }
            Kind::Light => {
                let light: Light = read(&name, toml)?;
                check(&name, "azimuth", (0.0..=360.0).contains(&light.azimuth))?;
                let above = light.elevation > 0.0 && light.elevation <= 90.0;
                check(&name, "elevation", above)?;
                check(&name, "ambient", within_one(f64::from(light.ambient)))?;
                check(&name, "distance", light.distance >= 0.0)?;
                check(&name, "exposure", light.exposure > 0.0)?;
                self.lights.insert(name, light);
            }
        }
        Ok(())
    }
}

/// Linear reflectance as sRGB bytes.
pub fn to_bytes(linear: Band) -> [u8; 3] {
    linear.map(|v| (linear_to_srgb(v) * 255.0).round() as u8)
}

fn read<T: DeserializeOwned>(name: &str, toml: &str) -> Result<T, ConfigError> {
    toml::from_str(toml).map_err(|e| ConfigError {
        name: name.to_owned(),
        problem: e.to_string(),
    })
}

fn within_one(value: f64) -> bool {
    (0.0..=1.0).contains(&value)
}

fn check(name: &str, field: &str, holds: bool) -> Result<(), ConfigError> {
    if holds {
        return Ok(());
    }
    Err(ConfigError {
        name: name.to_owned(),
        problem: format!("{field} is out of range"),
    })
}
