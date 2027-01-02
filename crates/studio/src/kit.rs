//! What a painter is given to work with, and what is on each of its brushes.

use std::collections::BTreeMap;

use bottega_engine::{Brushes, Library, Model, Shares};
use bottega_score::{Cleaning, Mark};
use serde::{Deserialize, Serialize};

use crate::mixes::Mixes;
use crate::passage::NO_PAINT;

/// How far a tint has to move a color before the painter is told, in CIELAB
/// units. By eye: about where two patches side by side stop passing for one
/// color at a glance.
const PLAIN: f64 = 10.0;
/// Least share of other paint worth telling of.
const TRACE: f64 = 0.005;

/// The starting condition of a run with constraints on (D67).
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Kit {
    /// The pigments on offer.
    pub tubes: Vec<String>,
    /// How many of them the painter may have.
    pub most_tubes: usize,
    /// How many there are of each kind of brush.
    pub brushes: BTreeMap<String, u32>,
}

impl Kit {
    /// Reads a kit. Every brush in it has to exist.
    pub fn read(toml: &str, library: &Library) -> Result<Self, String> {
        let kit: Self = toml::from_str(toml).map_err(|e| e.to_string())?;
        if kit.brushes.is_empty() {
            return Err("a kit needs at least one brush".to_owned());
        }
        for (tool, count) in &kit.brushes {
            if !library.tools.contains_key(tool) {
                return Err(format!("there is no tool named {tool}"));
            }
            if *count == 0 {
                return Err(format!("there are no {tool} brushes; leave it out"));
            }
        }
        for (index, tube) in kit.tubes.iter().enumerate() {
            if !library.pigments.contains_key(tube) {
                return Err(format!("there is no pigment named {tube}"));
            }
            if kit.tubes[..index].contains(tube) {
                return Err(format!("{tube} is on offer twice"));
            }
        }
        if kit.tubes.is_empty() || kit.most_tubes == 0 {
            return Err("a painter needs at least one tube".to_owned());
        }
        Ok(kit)
    }

    /// The tubes a painter has after asking for more, in the order it took them.
    pub fn choose(&self, has: &[String], asked: &[String]) -> Result<Vec<String>, String> {
        let mut tubes = has.to_vec();
        for tube in asked {
            if !self.tubes.contains(tube) {
                return Err(format!(
                    "there is no tube named {tube}; there are {}",
                    self.tubes.join(", ")
                ));
            }
            if !tubes.contains(tube) {
                tubes.push(tube.clone());
            }
        }
        if tubes.len() == has.len() {
            return Err("name at least one tube you do not have yet".to_owned());
        }
        if tubes.len() > self.most_tubes {
            return Err(format!(
                "that would make {} tubes, and you may have {}",
                tubes.len(),
                self.most_tubes
            ));
        }
        Ok(tubes)
    }

    /// Finds a brush by the name a painter gives it, such as `round-hog 2`.
    pub fn brush(&self, name: &str) -> Result<(String, u32), String> {
        name.trim()
            .rsplit_once(' ')
            .and_then(|(tool, number)| {
                let number = number.parse().ok()?;
                let count = *self.brushes.get(tool.trim())?;
                (1..=count)
                    .contains(&number)
                    .then(|| (tool.trim().to_owned(), number))
            })
            .ok_or_else(|| {
                format!(
                    "there is no brush named {name}; you have {}",
                    self.names().join(", ")
                )
            })
    }

    /// Every kind of brush with its numbers.
    pub fn names(&self) -> Vec<String> {
        let name = |(tool, count): (&String, &u32)| numbered(tool, *count);
        self.brushes.iter().map(name).collect()
    }
}

/// `round-hog 1 to 3`, or `round-hog 1` if there is only one.
pub fn numbered(tool: &str, count: u32) -> String {
    match count {
        1 => format!("{tool} 1"),
        _ => format!("{tool} 1 to {count}"),
    }
}

/// What each mark is really made with, working forward from the brushes. Empty for
/// one made with a clean brush and no paint.
pub fn tinted(
    brushes: &mut Brushes,
    marks: &[Mark],
    cleanings: &[Cleaning],
    library: &Library,
    cell: f64,
) -> Vec<Shares> {
    let mut cleanings = cleanings.iter().peekable();
    let paints = marks.iter().enumerate().map(|(index, mark)| {
        while let Some(cleaning) = cleanings.next_if(|c| c.after <= index) {
            brushes.clean(cleaning);
        }
        brushes.take(mark, &library.tools[&mark.tool], cell)
    });
    paints.collect()
}

/// The color of paint where it lies thick.
pub fn color(paint: &Shares, library: &Library) -> [u8; 3] {
    if paint.is_empty() {
        NO_PAINT
    } else {
        library.mixture_color(paint)
    }
}

/// One line on the brushes that are not clean.
pub fn state(brushes: &Brushes, mixes: &Mixes, library: &Library, model: &Model) -> String {
    let used: Vec<String> = brushes
        .used()
        .map(|((tool, number), held)| {
            if held.recipe.is_empty() {
                let lifted = describe(&held.mixed(), library, model);
                return format!("{tool} {number}: {lifted}, lifted from the canvas");
            }
            let paint = mixes
                .name_of(&held.recipe)
                .unwrap_or_else(|| describe(&held.recipe, library, model));
            let other = held.other();
            let other = if other >= TRACE {
                format!(", {:.0}% other paint", (other * 100.0).max(1.0))
            } else {
                String::new()
            };
            format!("{tool} {number}: {paint}{other}")
        })
        .collect();
    if used.is_empty() {
        "All your brushes are clean.".to_owned()
    } else {
        format!("On the brushes: {}. The others are clean.", used.join("; "))
    }
}

/// A color without a name: the pigment if there is one, or how it looks.
fn describe(recipe: &Shares, library: &Library, model: &Model) -> String {
    match &recipe[..] {
        [(pigment, _)] => pigment.clone(),
        _ => hex(model.preview_color(recipe, library)),
    }
}

pub fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Whether two colors are plainly different to look at.
pub fn plainly_differ(a: [u8; 3], b: [u8; 3]) -> bool {
    let (a, b) = (lab(a), lab(b));
    let squares = a.iter().zip(b).map(|(a, b)| (a - b) * (a - b));
    squares.sum::<f64>().sqrt() > PLAIN
}

/// CIELAB under the white that sRGB is made for.
fn lab(color: [u8; 3]) -> [f64; 3] {
    let [r, g, b] = color.map(|v| {
        let v = f64::from(v) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    let [x, y, z] = [
        (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.9505,
        0.2126 * r + 0.7152 * g + 0.0722 * b,
        (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.089,
    ]
    .map(|v| {
        if v > 0.008_856 {
            v.cbrt()
        } else {
            7.787 * v + 16.0 / 116.0
        }
    });
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}
