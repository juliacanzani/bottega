use kurbo::{BezPath, PathEl};
use roxmltree::{Document, Node};

use crate::{Angle, Cleaning, Error, Header, Lean, MATERIAL, Mark, NAMESPACE, Painting, Pressure};

const SVG: &str = "http://www.w3.org/2000/svg";

/// Reads a painting file and checks everything that can be checked without
/// knowing which tools and pigments exist.
pub fn parse(text: &str) -> Result<Painting, Error> {
    let document = Document::parse(text).map_err(|e| Error::Xml(e.to_string()))?;
    let root = Element(document.root_element());
    if !root.0.has_tag_name((SVG, "svg")) {
        return Err(root.invalid("the root element must be an SVG <svg>"));
    }
    let header = header(&root)?;

    let mut marks: Vec<Mark> = Vec::new();
    let mut cleanings: Vec<Cleaning> = Vec::new();
    let mut clock = 0.0;
    let mut on_time = |element: &Element, start: f64| {
        if start < clock {
            return Err(Error::TimeBackwards {
                line: element.line(),
                before: clock,
                after: start,
            });
        }
        clock = start;
        Ok(())
    };
    for (index, node) in root.0.children().filter(Node::is_element).enumerate() {
        let element = Element(node);
        if node.has_tag_name((SVG, "rect")) && index == 0 {
            // The ground of the flat preview. The engine draws its own.
            element.only(&[])?;
        } else if node.has_tag_name((SVG, "path")) {
            let mark = mark(&element, header.constraints)?;
            on_time(&element, mark.start)?;
            if mark.brush.is_some() && !header.constraints {
                return Err(element.invalid("with constraints off, brushes have no numbers"));
            }
            if let Some(last) = marks.last()
                && last.brush.is_some() != mark.brush.is_some()
            {
                return Err(element.invalid("either every mark has a brush number or none does"));
            }
            marks.push(mark);
        } else if node.has_tag_name((NAMESPACE, "clean")) {
            let cleaning = cleaning(&element, marks.len())?;
            on_time(&element, cleaning.start)?;
            if !header.constraints || marks.last().is_some_and(|m| m.brush.is_none()) {
                return Err(element.invalid("only brushes with numbers can be cleaned"));
            }
            cleanings.push(cleaning);
        } else {
            return Err(element.invalid(format!(
                "unexpected <{}>; a painting holds one <rect> for the ground, then <path> marks \
                 and <clean> between them",
                node.tag_name().name()
            )));
        }
    }
    Ok(Painting {
        header,
        marks,
        cleanings,
    })
}

fn header(root: &Element) -> Result<Header, Error> {
    root.only(&[
        "engine",
        "performer",
        "support",
        "medium",
        "seed",
        "constraints",
        "cell",
    ])?;
    let (width, height) = root
        .0
        .attribute("viewBox")
        .and_then(|v| {
            let v: Vec<f64> = v
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<_, _>>()
                .ok()?;
            match v[..] {
                [0.0, 0.0, w, h] if positive(w) && positive(h) => Some((w, h)),
                _ => None,
            }
        })
        .ok_or_else(|| root.invalid("viewBox must be \"0 0 width height\", in meters"))?;
    let cell = root.number("cell")?;
    if !positive(cell) || cell > width.min(height) {
        return Err(root.invalid("cell must be above zero and no larger than the picture"));
    }
    Ok(Header {
        engine: root.required("engine")?.to_owned(),
        performer: root
            .0
            .attribute((NAMESPACE, "performer"))
            .unwrap_or(MATERIAL)
            .to_owned(),
        support: root.required("support")?.to_owned(),
        medium: root.required("medium")?.to_owned(),
        seed: root
            .required("seed")?
            .parse()
            .map_err(|_| root.invalid("seed must be a whole number from 0 up"))?,
        constraints: match root.required("constraints")? {
            "on" => true,
            "off" => false,
            _ => return Err(root.invalid("constraints must be \"on\" or \"off\"")),
        },
        width,
        height,
        cell,
    })
}

fn mark(element: &Element, constraints: bool) -> Result<Mark, Error> {
    element.only(&[
        "tool", "brush", "pigments", "load", "pressure", "tilt", "lean", "angle", "blends",
        "ruled", "start",
    ])?;
    let blends = match element.0.attribute((NAMESPACE, "blends")) {
        Some(_) if constraints => {
            return Err(element.invalid("with constraints on, wet paint always blends"));
        }
        Some("on") => true,
        Some("off") => false,
        Some(_) => return Err(element.invalid("blends must be \"on\" or \"off\"")),
        None => constraints,
    };
    if element.0.children().any(|c| c.is_element()) {
        return Err(element.invalid("a mark cannot contain other elements"));
    }
    let load = element.number("load")?;
    let named = element.0.has_attribute((NAMESPACE, "pigments"));
    if load < 0.0 || named != (load > 0.0) {
        return Err(element.invalid(
            "load must be above zero, in cubic meters, or zero for a mark without pigments",
        ));
    }
    let brush = element
        .0
        .attribute((NAMESPACE, "brush"))
        .map(|number| whole(number).ok_or_else(|| element.invalid(BRUSH_NUMBER)))
        .transpose()?;
    Ok(Mark {
        path: path(element)?,
        tool: element.required("tool")?.to_owned(),
        brush,
        pigments: if named {
            pigments(element)?
        } else {
            Vec::new()
        },
        load,
        pressure: pressure(element)?,
        lean: lean(element)?,
        angle: angle(element)?,
        blends,
        ruled: match element.0.attribute((NAMESPACE, "ruled")) {
            None | Some("off") => false,
            Some("on") => true,
            Some(_) => return Err(element.invalid("ruled must be \"on\" or \"off\"")),
        },
        start: start(element)?,
    })
}

fn cleaning(element: &Element, after: usize) -> Result<Cleaning, Error> {
    element.only(&["brushes", "start"])?;
    let mut brushes: Vec<(String, u32)> = Vec::new();
    for (tool, number) in element.pairs("brushes")? {
        let number = whole(number).ok_or_else(|| element.invalid(BRUSH_NUMBER))?;
        brushes.push((tool.to_owned(), number));
    }
    Ok(Cleaning {
        after,
        brushes,
        start: start(element)?,
    })
}

const BRUSH_NUMBER: &str = "a brush number must be a whole number from 1 up";

fn whole(number: &str) -> Option<u32> {
    number.parse().ok().filter(|&n| n > 0)
}

fn start(element: &Element) -> Result<f64, Error> {
    let start = element.number("start")?;
    if start < 0.0 {
        return Err(element.invalid("start must not be negative"));
    }
    Ok(start)
}

fn path(element: &Element) -> Result<BezPath, Error> {
    let data = element
        .0
        .attribute("d")
        .ok_or_else(|| element.invalid("a mark needs a path in d"))?;
    let path = BezPath::from_svg(data)
        .map_err(|e| element.invalid(format!("the path does not read: {e}")))?;
    let moves = path
        .elements()
        .iter()
        .filter(|e| matches!(e, PathEl::MoveTo(_)))
        .count();
    if moves != 1 || path.elements().len() < 2 {
        return Err(element.invalid(
            "a mark is one unbroken path; for a dab, draw a line of no length (\"M x y h 0\")",
        ));
    }
    if !path.is_finite() {
        return Err(element.invalid("the path holds a number that is not finite"));
    }
    Ok(path)
}

fn pigments(element: &Element) -> Result<Vec<(String, f64)>, Error> {
    let bad = || element.invalid("pigments must read \"name parts, name parts\", each named once");
    let mut pigments: Vec<(String, f64)> = Vec::new();
    for (name, parts) in element.pairs("pigments")? {
        let parts: f64 = parts.parse().map_err(|_| bad())?;
        if !positive(parts) || pigments.iter().any(|(n, _)| n == name) {
            return Err(bad());
        }
        pigments.push((name.to_owned(), parts));
    }
    Ok(pigments)
}

fn pressure(element: &Element) -> Result<Pressure, Error> {
    let bad = || {
        element.invalid(
            "pressure must read \"position pressure, position pressure\", \
             both from 0 to 1, with positions rising",
        )
    };
    let stops = element.stops("pressure")?.ok_or_else(bad)?;
    Pressure::new(stops).ok_or_else(bad)
}

fn lean(element: &Element) -> Result<Option<Lean>, Error> {
    let [tilt, toward] = ["tilt", "lean"].map(|name| element.0.has_attribute((NAMESPACE, name)));
    if !tilt && !toward {
        return Ok(None);
    }
    if tilt != toward {
        return Err(element.invalid(
            "tilt says how far the handle leans and lean which way; give both or neither",
        ));
    }
    let bad = || {
        element.invalid(
            "tilt and lean must read \"position degrees, position degrees\", with positions \
             rising from 0 to 1 and tilt from 0 to 80",
        )
    };
    let tilt = element.stops("tilt")?.ok_or_else(bad)?;
    let toward = element.stops("lean")?.ok_or_else(bad)?;
    let toward = Angle::new(toward).ok_or_else(bad)?;
    Lean::new(tilt, toward).ok_or_else(bad).map(Some)
}

fn angle(element: &Element) -> Result<Option<Angle>, Error> {
    if !element.0.has_attribute((NAMESPACE, "angle")) {
        return Ok(None);
    }
    let stops = element.stops("angle")?;
    stops.and_then(Angle::new).map(Some).ok_or_else(|| {
        element.invalid(
            "angle must read \"position degrees, position degrees\", with positions rising \
             from 0 to 1",
        )
    })
}

fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

/// An XML element, with errors that carry its line.
struct Element<'a, 'input>(Node<'a, 'input>);

impl<'a> Element<'a, '_> {
    fn line(&self) -> u32 {
        self.0.document().text_pos_at(self.0.range().start).row
    }

    fn invalid(&self, problem: impl Into<String>) -> Error {
        Error::Invalid {
            line: self.line(),
            problem: problem.into(),
        }
    }

    /// Refuses engine attributes outside `known`, and a transform, which would
    /// move the preview but not the painting.
    fn only(&self, known: &[&str]) -> Result<(), Error> {
        for attribute in self.0.attributes() {
            let name = attribute.name();
            match attribute.namespace() {
                Some(NAMESPACE) if !known.contains(&name) => {
                    return Err(self.invalid(format!("unknown attribute {name}")));
                }
                None if name == "transform" => {
                    return Err(self.invalid("transform is not allowed"));
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn required(&self, name: &str) -> Result<&'a str, Error> {
        self.0
            .attribute((NAMESPACE, name))
            .filter(|v| !v.trim().is_empty())
            .ok_or_else(|| self.invalid(format!("{name} is missing")))
    }

    fn number(&self, name: &str) -> Result<f64, Error> {
        self.required(name)?
            .parse()
            .ok()
            .filter(|v: &f64| v.is_finite())
            .ok_or_else(|| self.invalid(format!("{name} must be a number")))
    }

    /// Reads "0 1, 0.5 2" as positions with values. None if one is not a number.
    fn stops(&self, name: &str) -> Result<Option<Vec<(f64, f64)>>, Error> {
        let pairs = self.pairs(name)?;
        let number = |word: &str| word.parse().ok();
        Ok(pairs
            .into_iter()
            .map(|(position, value)| Some((number(position)?, number(value)?)))
            .collect())
    }

    /// Reads "a b, c d" as pairs.
    fn pairs(&self, name: &str) -> Result<Vec<(&'a str, &'a str)>, Error> {
        self.required(name)?
            .split(',')
            .map(|pair| {
                let mut words = pair.split_whitespace();
                match (words.next(), words.next(), words.next()) {
                    (Some(a), Some(b), None) => Ok((a, b)),
                    _ => Err(self.invalid(format!("{name} must be pairs separated by commas"))),
                }
            })
            .collect()
    }
}
