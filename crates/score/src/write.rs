use std::fmt::Write;

use kurbo::{BezPath, PathEl, Point};

use crate::append::END;
use crate::{Cleaning, Header, MATERIAL, Mark, NAMESPACE};

/// How a mark looks in the flat preview.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Preview {
    pub color: [u8; 3],
    /// In meters.
    pub width: f64,
    /// Whether the ends are round or cut off straight.
    pub round: bool,
    /// Drawn see-through, since the brush was not loaded.
    pub bare: bool,
}

/// How strongly the flat preview draws a stroke of a brush that was not loaded.
pub const SEE_THROUGH: f64 = 0.35;

/// An empty painting: its header, and the ground of the flat preview.
pub fn new_file(header: &Header, ground: [u8; 3]) -> String {
    let Header { width, height, .. } = header;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:b=\"{NAMESPACE}\" \
         viewBox=\"0 0 {width} {height}\"\n  b:engine=\"{}\"{} b:support=\"{}\" b:medium=\"{}\" \
         b:seed=\"{}\" b:constraints=\"{}\" b:cell=\"{}\">\n  \
         <rect width=\"{width}\" height=\"{height}\" fill=\"{}\"/>\n{END}\n",
        escape(&header.engine),
        match &*header.performer {
            MATERIAL => String::new(),
            name => format!(" b:performer=\"{}\"", escape(name)),
        },
        escape(&header.support),
        escape(&header.medium),
        header.seed,
        if header.constraints { "on" } else { "off" },
        header.cell,
        hex(ground),
    )
}

/// Adds marks to the end of a painting file. `text` must be a valid one.
///
/// Positions are kept to a micrometer, so perform the marks as they read back
/// from the file and not as they were passed in.
pub fn append(text: &str, marks: &[(Mark, Preview)]) -> String {
    let body = text.trim_end();
    let mut grown = body.strip_suffix(END).unwrap_or(body).to_owned();
    // Only then does a mark say whether it blends.
    let free = body.contains("b:constraints=\"off\"");
    for (mark, preview) in marks {
        write_mark(&mut grown, mark, preview, free);
    }
    grown.push_str(END);
    grown.push('\n');
    grown
}

/// Adds a cleaning to the end of a painting file. `text` must be a valid one.
/// Its place among the marks is the end, whatever `after` says.
pub fn append_cleaning(text: &str, cleaning: &Cleaning) -> String {
    let body = text.trim_end();
    let brushes: Vec<String> = cleaning
        .brushes
        .iter()
        .map(|(tool, number)| format!("{} {number}", escape(tool)))
        .collect();
    format!(
        "{}  <b:clean b:brushes=\"{}\" b:start=\"{}\"/>\n{END}\n",
        body.strip_suffix(END).unwrap_or(body),
        brushes.join(", "),
        cleaning.start,
    )
}

fn write_mark(out: &mut String, mark: &Mark, preview: &Preview, blends_written: bool) {
    let pigments = match &mark.pigments[..] {
        [] => String::new(),
        pigments => format!(
            " b:pigments=\"{}\"",
            pairs(pigments.iter().map(|(name, parts)| (escape(name), *parts)))
        ),
    };
    let pressure = pairs(mark.pressure.stops.iter().copied());
    let lean = mark.lean.as_ref().map_or(String::new(), |lean| {
        let [tilt, toward] =
            [&lean.tilt, &lean.toward.stops].map(|stops| pairs(stops.iter().copied()));
        format!(" b:tilt=\"{tilt}\" b:lean=\"{toward}\"")
    });
    let angle = mark.angle.as_ref().map_or(String::new(), |angle| {
        format!(" b:angle=\"{}\"", pairs(angle.stops.iter().copied()))
    });
    write!(
        out,
        "  <path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"{}\" \
         stroke-linejoin=\"round\"{}\n    b:tool=\"{}\"{}{pigments} b:load=\"{:e}\" \
         b:pressure=\"{pressure}\"{lean}{angle}{}{} b:start=\"{}\"/>\n",
        micrometers(&mark.path).to_svg(),
        hex(preview.color),
        round(preview.width, 1e6),
        if preview.round { "round" } else { "butt" },
        if preview.bare {
            format!(" stroke-opacity=\"{SEE_THROUGH}\"")
        } else {
            String::new()
        },
        escape(&mark.tool),
        mark.brush
            .map_or(String::new(), |number| format!(" b:brush=\"{number}\"")),
        mark.load,
        if blends_written && mark.blends {
            " b:blends=\"on\""
        } else {
            ""
        },
        if mark.ruled { " b:ruled=\"on\"" } else { "" },
        mark.start,
    )
    .expect("writing to a string does not fail");
}

fn pairs<T: std::fmt::Display>(pairs: impl Iterator<Item = (T, f64)>) -> String {
    pairs
        .map(|(a, b)| format!("{a} {b}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The path with every coordinate rounded to a micrometer.
pub fn micrometers(path: &BezPath) -> BezPath {
    let near = |p: Point| Point::new(round(p.x, 1e6), round(p.y, 1e6));
    path.elements()
        .iter()
        .map(|element| match *element {
            PathEl::MoveTo(p) => PathEl::MoveTo(near(p)),
            PathEl::LineTo(p) => PathEl::LineTo(near(p)),
            PathEl::QuadTo(a, p) => PathEl::QuadTo(near(a), near(p)),
            PathEl::CurveTo(a, b, p) => PathEl::CurveTo(near(a), near(b), near(p)),
            PathEl::ClosePath => PathEl::ClosePath,
        })
        .collect()
}

fn round(value: f64, steps: f64) -> f64 {
    (value * steps).round() / steps
}

fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('"', "&quot;")
}
