//! Plays a painter: a scripted MCP client talking to `bottega studio` as a
//! harness would. Needs a graphics device; a software one will do.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Output, Stdio};

use base64::Engine;
use serde_json::{Value, json};

fn bottega(arguments: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bottega"));
    command
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .args(arguments);
    command
}

fn run(arguments: &[&str]) -> Output {
    bottega(arguments).output().unwrap()
}

struct Painter {
    studio: Child,
    to: ChildStdin,
    from: BufReader<ChildStdout>,
    requests: u32,
    file: PathBuf,
    _folder: tempfile::TempDir,
}

fn tubes() -> Value {
    json!({ "tubes": [
        "titanium-white", "ultramarine", "cadmium-yellow", "yellow-ochre", "ivory-black",
    ] })
}

struct Answer {
    failed: bool,
    /// All text, one block to a line. The progress reminder is last.
    text: String,
    picture: Option<Vec<u8>>,
}

impl Painter {
    /// Has spent a turn on choosing its tubes.
    fn start(turns: u32) -> Self {
        let mut painter = Self::start_with(turns, &[]);
        let chosen = painter.call("choose_tubes", tubes());
        assert!(!chosen.failed, "{}", chosen.text);
        painter
    }

    fn start_with(turns: u32, options: &[&str]) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("new/painting.svg");
        let mut studio = bottega(&["studio", file.to_str().unwrap()])
            .args(["--turns", &turns.to_string()])
            .args(options)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut painter = Self {
            to: studio.stdin.take().unwrap(),
            from: BufReader::new(studio.stdout.take().unwrap()),
            studio,
            requests: 0,
            file,
            _folder: folder,
        };
        painter.request(
            "initialize",
            json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": { "name": "scripted", "version": "0" },
            }),
        );
        painter.send(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
        painter
    }

    fn send(&mut self, message: Value) {
        writeln!(self.to, "{message}").unwrap();
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        self.requests += 1;
        let id = self.requests;
        self.send(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        let mut line = String::new();
        self.from.read_line(&mut line).unwrap();
        let answer: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(answer["id"], id, "{answer}");
        answer["result"].clone()
    }

    fn call(&mut self, tool: &str, arguments: Value) -> Answer {
        let result = self.request(
            "tools/call",
            json!({ "name": tool, "arguments": arguments }),
        );
        let content = result["content"].as_array().unwrap();
        let texts: Vec<&str> = content.iter().filter_map(|c| c["text"].as_str()).collect();
        Answer {
            failed: result["isError"] == true,
            text: texts.join("\n"),
            picture: content
                .iter()
                .find_map(|c| c["data"].as_str())
                .map(|data| base64::prelude::BASE64_STANDARD.decode(data).unwrap()),
        }
    }

    fn painting(&self) -> String {
        fs::read_to_string(&self.file).unwrap()
    }
}

impl Drop for Painter {
    fn drop(&mut self) {
        let _ = self.studio.kill();
        let _ = self.studio.wait();
    }
}

/// The columns a picture differs from another in, as the first and one past
/// the last.
fn changed(before: &[u8], after: &[u8]) -> (usize, usize) {
    let pixels = |file: &[u8]| {
        let mut reader = png::Decoder::new(std::io::Cursor::new(file.to_vec()))
            .read_info()
            .unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let width = reader.next_frame(&mut pixels).unwrap().width as usize;
        (pixels, width)
    };
    let ((before, width), (after, _)) = (pixels(before), pixels(after));
    let columns = before
        .chunks(3)
        .zip(after.chunks(3))
        .enumerate()
        .filter(|(_, (a, b))| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 60))
        .map(|(index, _)| index % width);
    let (first, last) = columns.fold((width, 0), |(f, l), c| (f.min(c), l.max(c)));
    (first, last + 1)
}

#[test]
fn a_preview_shows_where_the_paint_will_land() {
    // At 3 pixels to a millimeter. Half the 36 mm brush reaches past each end
    // at full pressure, and 37% of that at a tenth of it. An eighth of the 12 mm
    // flat does.
    for (tool, load, pressure, left, right) in [
        ("large-round-hog 1", 5000, json!([1, 0.1]), 82.0, 306.7),
        ("large-round-hog 1", 5000, json!([0.1, 1]), 93.3, 318.0),
        ("flat-hog 1", 1000, json!(1), 98.5, 301.5),
    ] {
        let mut painter = Painter::start(5);
        let mut passage = stroke(json!([[100, 150], [300, 150]]));
        passage["passage"][0]["tool"] = json!(tool);
        passage["passage"][0]["load"] = json!(load);
        passage["passage"][0]["pigments"] = json!({ "ultramarine": 1 });
        passage["passage"][0]["strokes"][0]["pressure"] = pressure;
        let blank = painter.call("look", json!({})).picture.unwrap();
        let preview = painter.call("preview", passage.clone()).picture.unwrap();
        painter.call("paint", passage);
        let painted = painter.call("look", json!({})).picture.unwrap();
        for (kind, picture) in [("preview", preview), ("painting", painted)] {
            let (first, last) = changed(&blank, &picture);
            let (first, last) = (first as f64 / 3.0, last as f64 / 3.0);
            assert!(
                (first - left).abs() < 3.0 && (last - right).abs() < 3.0,
                "{kind} reaches from {first} to {last} mm, not {left} to {right}"
            );
        }
    }
}

#[test]
fn a_preview_shows_a_glaze_as_light_as_it_will_be() {
    let mut painter = Painter::start(5);
    let mut glaze = stroke(json!([[100, 150], [300, 150]]));
    glaze["passage"][0]["tool"] = json!("large-round-hog 1");
    glaze["passage"][0]["load"] = json!(1500);
    glaze["passage"][0]["pigments"] = json!({ "ultramarine": 1, "linseed-oil": 15 });
    let preview = painter.call("preview", glaze.clone()).picture.unwrap();
    assert!(!painter.call("paint", glaze).failed);
    let painted = painter.call("look", json!({})).picture.unwrap();
    // The mean around the middle of the stroke, at 3 pixels to a millimeter.
    let mean = |file: &[u8]| {
        let mut reader = png::Decoder::new(std::io::Cursor::new(file.to_vec()))
            .read_info()
            .unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let width = reader.next_frame(&mut pixels).unwrap().width as usize;
        let places = (435..465).flat_map(|y| (555..645).map(move |x| (y * width + x) * 3));
        let blue: Vec<f64> = places.map(|at| f64::from(pixels[at + 2])).collect();
        blue.iter().sum::<f64>() / blue.len() as f64
    };
    let (shown, real) = (mean(&preview), mean(&painted));
    // Thick ultramarine has 72.
    assert!(real > 130.0, "{real}");
    assert!((shown - real).abs() < 25.0, "{shown} against {real}");
}

#[test]
fn a_preview_shows_what_has_become_of_the_canvas() {
    let band = |brush: &str, pigment: &str, y: f64| {
        json!({
            "tool": brush,
            "pigments": { pigment: 1, "titanium-white": 4 },
            "load": 5000,
            "strokes": [{ "points": [[60, y], [200, y]], "pressure": 1 }],
        })
    };
    let bare = |y: f64, times: usize| {
        let stroke = json!({ "points": [[70, y], [190, y]], "pressure": 0.8 });
        json!({ "passage": [{ "tool": "round-hog 1", "strokes": vec![stroke; times] }] })
    };
    let mut painter = Painter::start(6);
    let bands = json!({ "passage": [
        band("large-round-hog 1", "cadmium-yellow", 82.0),
        band("large-round-hog 2", "ultramarine", 118.0),
    ] });
    assert!(!painter.call("paint", bands).failed);
    // How red it is over the last 5 mm of the yellow, at 3 pixels to a millimeter. The
    // brush leaves furrows, so one place says little.
    let red = |painter: &mut Painter| {
        let preview = painter.call("preview", bare(200.0, 1));
        let picture = preview.picture.unwrap();
        let places = (285..300).flat_map(|y| (330..450).step_by(10).map(move |x| (x, y)));
        let reds: Vec<i32> = places.map(|(x, y)| pixel(&picture, x, y)[0]).collect();
        reds.iter().sum::<i32>() / reds.len() as i32
    };
    let before = red(&mut painter);
    // A hog brush along the edge softens it, which a preview of it does not show.
    assert!(!painter.call("paint", bare(100.0, 8)).failed);
    let after = red(&mut painter);
    assert!(before > after + 15, "{before} {after}");
}

#[test]
fn circles_along_a_line_are_drawn_by_the_studio() {
    let mut painter = Painter::start(4);
    let circled = |wide: f64| {
        json!({ "passage": [{
            "tool": "soft-blender 1",
            "strokes": [{ "points": [[60, 100], [200, 100]], "circles": wide, "pressure": 0.8 }],
        }] })
    };
    let refused = painter.call("preview", circled(0.0));
    assert!(refused.failed);
    assert!(
        refused.text.contains("passage[0].strokes[0].circles"),
        "{}",
        refused.text
    );
    assert!(!painter.call("paint", circled(13.0)).failed);
    // The file holds the circles like any other path.
    let painting = painter.painting();
    let path = painting.split("<path d=\"").nth(1).unwrap();
    let path = path.split('"').next().unwrap();
    assert!(path.matches('C').count() > 40, "{path}");
    assert!(!painting.contains("circles"));
}

/// Color of a pixel in a picture.
fn pixel(file: &[u8], column: usize, row: usize) -> [i32; 3] {
    let mut reader = png::Decoder::new(std::io::Cursor::new(file))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let width = reader.next_frame(&mut pixels).unwrap().width as usize;
    std::array::from_fn(|band| i32::from(pixels[3 * (row * width + column) + band]))
}

#[test]
fn a_soft_brush_blends_wet_paint_in_the_preview_and_leaves_dry_paint() {
    // Yellow above blue, meeting at 100 mm. At 3 pixels to a millimeter.
    let band = |brush: &str, pigment: &str, y: f64| {
        json!({
            "tool": brush,
            "pigments": { pigment: 1, "titanium-white": 4 },
            "load": 5000,
            "strokes": [{ "points": [[60, y], [200, y]], "pressure": 1 }],
        })
    };
    let soft = |points: Value| {
        json!({ "passage": [{
            "tool": "soft-blender 1",
            "strokes": [{ "points": points, "pressure": 0.8 }],
        }] })
    };
    // Up from the blue into the yellow.
    let across = || soft(json!([[130, 112], [130, 88]]));
    let mut painter = Painter::start(6);
    let bands = json!({ "passage": [
        band("large-round-hog 1", "cadmium-yellow", 82.0),
        band("large-round-hog 2", "ultramarine", 118.0),
    ] });
    assert!(!painter.call("paint", bands).failed);

    let mut moved = |draft: Value| {
        let plain = painter.call("preview", soft(json!([[300, 200], [320, 200]])));
        let (plain, worked) = (plain.picture.unwrap(), {
            let preview = painter.call("preview", draft);
            assert!(!preview.failed, "{}", preview.text);
            preview.picture.unwrap()
        });
        let [before, after] = [plain, worked].map(|picture| pixel(&picture, 390, 294));
        (before, after)
    };
    let (yellow, blended) = moved(across());
    let [red, green, blue] = blended;
    assert!(yellow[0] - red > 30, "{yellow:?} stayed {blended:?}");
    assert!(green > red && green > blue, "{blended:?} is not green");

    // Along the middle of one color there is nothing to blend.
    let (before, after) = moved(soft(json!([[110, 90], [150, 90]])));
    assert_eq!(before, after);

    painter.call("wait", json!({ "minutes": 40000 }));
    let plain = painter.call("preview", soft(json!([[300, 200], [320, 200]])));
    let dry = painter.call("preview", across());
    assert!(
        plain.picture.unwrap() == dry.picture.unwrap(),
        "dry paint was worked"
    );
}

#[test]
fn a_line_spread_by_a_soft_brush_previews_as_it_will_look() {
    // A thin line of yellow on wet blue holds more paint than it seems to.
    let stroke = |tool: &str, points: Value| json!({ "tool": tool, "strokes": [{ "points": points, "pressure": 0.8 }] });
    let mut blue = stroke("large-round-hog 1", json!([[60, 100], [200, 100]]));
    blue["pigments"] = json!({ "ultramarine": 1, "titanium-white": 4 });
    blue["load"] = json!(5000);
    let mut line = stroke("hairline 1", json!([[90, 100], [170, 100]]));
    line["pigments"] = json!({ "cadmium-yellow": 1, "titanium-white": 1 });
    line["load"] = json!(25);
    let mut painter = Painter::start(6);
    let painted = painter.call("paint", json!({ "passage": [blue, line] }));
    assert!(!painted.failed, "{}", painted.text);

    let mut spread = stroke("small-soft-blender 1", json!([[90, 100], [170, 100]]));
    spread["strokes"][0]["circles"] = json!(3.5);
    let spread = json!({ "passage": [spread] });
    // Mean color just beside the line, at 3 pixels to a millimeter.
    let beside = |picture: &[u8]| {
        let places: Vec<_> = (330..450)
            .step_by(10)
            .map(|x| pixel(picture, x, 303))
            .collect();
        [0, 1, 2].map(|band| places.iter().map(|color| color[band]).sum::<i32>() / 12)
    };
    let before = beside(&painter.call("look", json!({})).picture.unwrap());
    let drawn = beside(&painter.call("preview", spread.clone()).picture.unwrap());
    assert!(!painter.call("paint", spread).failed);
    let after = beside(&painter.call("look", json!({})).picture.unwrap());
    eprintln!("{before:?} {drawn:?} {after:?}");
    // Nearly as far from blue as it will be.
    let [drawn, painted] = [drawn, after].map(|color| before[2] - color[2]);
    assert!(painted > 50, "{painted}");
    assert!(
        drawn > painted * 2 / 3 && drawn < painted * 4 / 3,
        "{drawn} drawn, {painted} painted"
    );
}

#[test]
fn a_soft_brush_drags_wet_paint_onto_dry_in_the_preview() {
    let stroke = |tool: &str, points: Value| json!({ "tool": tool, "strokes": [{ "points": points, "pressure": 0.8 }] });
    let mut bar = stroke("round-hog 1", json!([[100, 60], [100, 140]]));
    bar["pigments"] = json!({ "ivory-black": 1 });
    bar["load"] = json!(200);
    let mut painter = Painter::start(6);
    let painted = painter.call("paint", json!({ "passage": [bar] }));
    assert!(!painted.failed, "{}", painted.text);

    let across = json!({ "passage": [stroke("soft-blender 1", json!([[70, 100], [230, 100]]))] });
    let mut light = |draft: &Value| {
        let picture = painter.call("preview", draft.clone()).picture.unwrap();
        // Before the bar, just past it and far past it. At 3 pixels to a millimeter.
        [80, 112, 220].map(|x| pixel(&picture, 3 * x, 300)[1])
    };
    let [before, near, far] = light(&across);
    assert!(near < far - 40 && far < before - 5, "{before} {near} {far}");

    painter.call("wait", json!({ "minutes": 40000 }));
    let mut light = |draft: &Value| {
        let picture = painter.call("preview", draft.clone()).picture.unwrap();
        pixel(&picture, 336, 300)[1]
    };
    assert_eq!(light(&across), before, "dry paint was dragged");
}

#[test]
fn a_glaze_from_a_big_brush_reaches_the_canvas_as_previewed() {
    // Little paint for so large a brush: runny it covers, stiff it breaks up.
    let stroke = |y: f64, oil: f64| {
        json!({
            "tool": "large-round-hog",
            "pigments": { "ultramarine": 1, "linseed-oil": oil },
            "load": 120,
            "strokes": [{ "points": [[60, y], [200, y]], "pressure": 0.8 }],
        })
    };
    let draft = json!({ "passage": [stroke(60.0, 9.0), stroke(160.0, 0.0)] });
    let mut painter = Painter::start_with(4, &["--no-constraints"]);
    // Mean red along the middle of each, at 3 pixels to a millimeter. Blue paint takes it
    // away.
    let red = |picture: &[u8]| {
        [60, 160].map(|y: usize| {
            let rows = (3 * y - 12..3 * y + 12).step_by(3);
            let places = rows.flat_map(|row| (270..510).step_by(10).map(move |x| (x, row)));
            let reds: Vec<i32> = places.map(|(x, row)| pixel(picture, x, row)[0]).collect();
            reds.iter().sum::<i32>() / reds.len() as i32
        })
    };
    let preview = painter.call("preview", draft.clone());
    assert!(!preview.failed, "{}", preview.text);
    let drawn = red(&preview.picture.unwrap());
    assert!(!painter.call("paint", draft).failed);
    let painted = red(&painter.call("look", json!({})).picture.unwrap());
    eprintln!("{drawn:?} {painted:?}");
    assert!(painted[0] < 150, "{painted:?}");
    for (drawn, painted) in drawn.iter().zip(painted) {
        assert!(
            (drawn - painted).abs() < 40,
            "{drawn} drawn, {painted} painted"
        );
    }
}

#[test]
fn a_held_brush_reaches_as_far_in_the_preview_as_on_the_canvas() {
    let mut painter = Painter::start_with(8, &["--no-constraints"]);
    let group = |tool: &str, y: f64, hold: Value| {
        let mut group = json!({
            "tool": tool,
            "pigments": { "ivory-black": 1 },
            "load": 300,
            "strokes": [{ "points": [[60, y], [140, y]], "pressure": 1 }],
        });
        let hold = hold.as_object().unwrap().clone();
        group.as_object_mut().unwrap().extend(hold);
        group
    };
    // Broad, slanted and edge-on; then lying across the stroke and along it.
    let draft = json!({ "passage": [
        group("flat-hog", 40.0, json!({})),
        group("flat-hog", 80.0, json!({ "angle": 30 })),
        group("flat-hog", 120.0, json!({ "angle": 0 })),
        group("round-hog", 160.0, json!({ "tilt": 80, "lean": 90 })),
        group("round-hog", 200.0, json!({ "tilt": 80, "lean": 0 })),
    ] });
    // Dark pixels down the middle of each stroke, at 3 to a millimeter.
    let widths = |picture: &[u8]| {
        [40, 80, 120, 160, 200].map(|y: usize| {
            let rows = 3 * (y - 18)..3 * (y + 18);
            rows.filter(|&row| pixel(picture, 300, row)[1] < 128)
                .count() as i32
        })
    };
    let preview = painter.call("preview", draft.clone());
    assert!(!preview.failed, "{}", preview.text);
    let drawn = widths(&preview.picture.unwrap());
    let [broad, slanted, thin, wide, narrow] = drawn;
    assert!(
        broad > slanted && slanted > thin && thin > 0 && wide > narrow,
        "{drawn:?}"
    );

    assert!(!painter.call("paint", draft).failed);
    let painted = widths(&painter.call("look", json!({})).picture.unwrap());
    for (drawn, painted) in drawn.iter().zip(painted) {
        assert!(
            (drawn - painted).abs() <= 4,
            "{drawn} drawn, {painted} painted"
        );
    }
    let painting = painter.painting();
    assert!(painting.contains("b:tilt=\"0 80\" b:lean=\"0 90\""));
    assert!(painting.contains("b:angle=\"0 30\""));

    for (tool, hold, field) in [
        ("round-hog", json!({ "angle": 30 }), "passage[0].angle"),
        ("round-hog", json!({ "tilt": 30 }), "give both or neither"),
        (
            "round-hog",
            json!({ "tilt": 85, "lean": 0 }),
            "passage[0].tilt",
        ),
        ("flat-hog", json!({ "angle": 400 }), "passage[0].angle"),
        (
            "flat-hog",
            json!({ "tilt": 30, "lean": -400 }),
            "passage[0].lean",
        ),
    ] {
        let wrong = json!({ "passage": [group(tool, 40.0, hold)] });
        let refused = painter.call("preview", wrong);
        assert!(
            refused.failed && refused.text.contains(field),
            "{}",
            refused.text
        );
    }
}

fn stroke(points: Value) -> Value {
    json!({ "passage": [{
        "tool": "round-hog 1",
        "pigments": { "ultramarine": 1, "titanium-white": 3 },
        "load": 200,
        "strokes": [{ "points": points, "pressure": 1 }],
    }] })
}

#[test]
fn every_call_costs_a_turn_and_the_limit_holds() {
    let mut painter = Painter::start_with(6, &[]);
    let draft = || stroke(json!([[50, 50], [150, 60]]));
    let last = |answer: Answer| answer.text.lines().last().unwrap().to_owned();

    // Calls that fail cost a turn like any other. Notes and previews cost none.
    let calls = [
        ("choose_tubes", tubes()),
        ("wait", json!({ "minutes": 10 })),
        ("erase", json!({})),
        ("look", json!({ "zoom": 3 })),
        (
            "note",
            json!({ "text": "The brush sheds.", "tool_problem": true }),
        ),
        ("preview", draft()),
        ("paint", draft()),
        ("paint", draft()),
        ("note", json!({ "text": "I ran out of turns." })),
    ];
    let expected = [
        "Turn 1 of 6. You may finish at any time.",
        "Turn 2 of 6. You may finish at any time.",
        "Turn 3 of 6. You may finish at any time.",
        "Turn 4 of 6. Warning: 2 turns left, then the painting stands as it is. \
         You may finish at any time.",
        "This was free. Turn 4 of 6. Warning: 2 turns left, then the painting stands as it \
         is. You may finish at any time.",
        "This was free. Turn 4 of 6. Warning: 2 turns left, then the painting stands as it \
         is. You may finish at any time.",
        "Turn 5 of 6. Warning: 1 turn left, then the painting stands as it is. \
         You may finish at any time.",
        "Turn 6 of 6. That was the last turn. The painting stands as it is. You may still \
         leave notes.",
        "This was free. Turn 6 of 6. That was the last turn. The painting stands as it is. \
         You may still leave notes.",
    ];
    for ((tool, arguments), expected) in calls.into_iter().zip(expected) {
        assert_eq!(last(painter.call(tool, arguments)), expected, "{tool}");
    }

    let notes = fs::read_to_string(painter.file.with_extension("notes.jsonl")).unwrap();
    assert_eq!(notes.lines().count(), 2);
    let note: Value = serde_json::from_str(notes.lines().next().unwrap()).unwrap();
    let expected =
        json!({ "turn": 4, "clock": 600.0, "tool_problem": true, "text": "The brush sheds." });
    assert_eq!(note, expected);

    let before = painter.painting();
    for _ in 0..2 {
        let refused = painter.call("paint", draft());
        assert!(refused.failed);
        assert!(refused.text.starts_with("All 6 turns are used."));
    }
    assert!(
        painter.painting() == before,
        "a refused call changed the file"
    );
}

#[test]
fn a_passage_lands_at_the_end_with_stamped_times() {
    let mut painter = Painter::start(20);
    painter.call("paint", stroke(json!([[20, 20], [60, 40], [100, 20]])));
    let first = painter.painting();
    let earlier = painter.file.with_extension("earlier");
    fs::write(&earlier, &first).unwrap();

    painter.call("wait", json!({ "minutes": 90 }));
    let painted = painter.call("paint", stroke(json!([[30, 30]])));
    assert!(!painted.failed, "{}", painted.text);

    let text = painter.painting();
    let added = text
        .strip_prefix(first.trim_end().strip_suffix("</svg>").unwrap())
        .unwrap();
    assert!(added.contains("b:start=\"5400\""), "{added}");
    assert!(added.contains("d=\"M0.03,0.03 L0.03,0.03\""), "{added}");
    assert!(added.contains("b:load=\"2e-7\""), "{added}");
    // The preview's color and width come from the pigments and the tool.
    assert!(added.contains("stroke-width=\"0.012\""), "{added}");
    assert!(first.contains("b:start=\"0\""));

    let (file, earlier) = (painter.file.to_str().unwrap(), earlier.to_str().unwrap());
    let checked = run(&["validate", file, "--since", earlier]);
    assert!(
        checked.status.success(),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
}

#[test]
fn nothing_sent_reaches_an_earlier_mark() {
    let mut painter = Painter::start(40);
    painter.call("paint", stroke(json!([[20, 20], [100, 20]])));
    let before = painter.painting();

    let with = |pointer: &str, value: Value| {
        let mut passage = stroke(json!([[20, 20], [100, 20]]));
        *passage.pointer_mut(pointer).unwrap() = value;
        passage
    };
    let mut timed = stroke(json!([[20, 20]]));
    timed["passage"][0]["start"] = json!(0);
    let mut half_good = stroke(json!([[20, 20]]));
    half_good["passage"][0]["strokes"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "points": [[20, 2000]], "pressure": 1 }));
    let refused = [
        ("paint", with("/passage/0/tool", json!("x\"/></svg>"))),
        ("paint", with("/passage/0/pigments", json!({ "a\" b": 1 }))),
        ("paint", with("/passage/0/pigments", json!({}))),
        (
            "paint",
            with("/passage/0/pigments", json!({ "ultramarine": -1 })),
        ),
        ("paint", with("/passage/0/load", json!(-200))),
        ("paint", with("/passage/0/load", json!(1e300))),
        ("paint", with("/passage/0/strokes/0/points", json!([]))),
        ("paint", with("/passage/0/strokes/0/pressure", json!(2))),
        ("paint", with("/passage/0/strokes/0/pressure", json!([1]))),
        ("paint", with("/passage", json!([]))),
        ("paint", timed),
        ("paint", half_good),
        ("wait", json!({ "minutes": -10 })),
        ("undo", json!({})),
    ];
    for (tool, arguments) in refused {
        let answer = painter.call(tool, arguments.clone());
        assert!(answer.failed, "{tool} took {arguments}");
        assert!(
            painter.painting() == before,
            "{tool} {arguments} changed the file"
        );
    }

    // The studio does not write over what something else did to the file.
    let edited = before.replace("2e-7", "3e-7");
    fs::write(&painter.file, &edited).unwrap();
    assert!(painter.call("paint", stroke(json!([[20, 20]]))).failed);
    assert!(painter.painting() == edited);
    fs::write(&painter.file, &before).unwrap();

    assert!(!painter.call("finish", json!({})).failed);
    assert!(painter.call("paint", stroke(json!([[20, 20]]))).failed);
    assert!(painter.painting() == before);

    let file = painter.file.to_str().unwrap();
    assert!(!run(&["studio", file, "--turns", "5"]).status.success());
    assert!(
        painter.painting() == before,
        "a second studio took over the file"
    );
}

#[test]
fn look_shows_what_render_writes() {
    let mut painter = Painter::start(20);
    painter.call("paint", stroke(json!([[20, 200], [200, 30], [380, 200]])));
    painter.call("wait", json!({ "minutes": 5 }));
    let mut second = stroke(json!([[40, 150], [200, 150], [200, 150], [220, 280]]));
    second["passage"][0]["pigments"] = json!({ "cadmium-yellow": 1 });
    second["passage"][0]["strokes"][0]["pressure"] = json!([0.2, 1, 1, 0.1]);
    let before = painter.painting();
    let draft = painter.call("preview", second.clone());
    assert!(draft.picture.is_some(), "{}", draft.text);
    assert!(painter.painting() == before, "a preview changed the file");
    painter.call("paint", second);

    let out = painter.file.with_extension("png");
    let render = |extra: &[&str]| {
        let mut arguments = vec!["render", painter.file.to_str().unwrap()];
        arguments.extend(["--out", out.to_str().unwrap(), "--longest", "1200"]);
        arguments.extend(extra);
        let run = run(&arguments);
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
        fs::read(&out).unwrap()
    };
    let whole = render(&[]);
    let part = render(&["--light", "raking", "--region", "150,20,100,60"]);

    let seen = painter.call("look", json!({})).picture.unwrap();
    assert!(seen == whole, "look and render differ");
    let region = json!({ "left": 150, "top": 20, "width": 100, "height": 60 });
    let seen = painter.call("look", json!({ "light": "raking", "region": region }));
    assert!(
        seen.picture.unwrap() == part,
        "a close look and render differ"
    );
}

#[test]
fn a_named_mix_works_like_a_pigment() {
    let mut painter = Painter::start(20);
    let passage = |mixes: Value, pigments: Value| {
        json!({ "mixes": mixes, "passage": [{
            "tool": "round-hog 1", "pigments": pigments, "load": 100,
            "strokes": [{ "points": [[50, 50], [90, 50]], "pressure": 1 }],
        }] })
    };
    let sky = json!({ "titanium-white": 3, "ultramarine": 1 });

    // A draft's mixes are gone after it.
    let draft = passage(json!({ "sky": sky }), json!({ "sky": 1 }));
    assert!(!painter.call("preview", draft.clone()).failed);
    let answer = painter.call("paint", passage(json!({}), json!({ "sky": 1 })));
    assert!(answer.failed && answer.text.contains("no tube or mix named sky"));

    // Made from each other, whatever order they come in.
    let both = json!({ "a-pale-sky": { "sky": 1, "titanium-white": 1 }, "sky": sky });
    let answer = painter.call("paint", passage(both, json!({ "a-pale-sky": 2 })));
    assert!(!answer.failed, "{}", answer.text);
    assert!(answer.text.contains("Your mixes: a-pale-sky, sky."));
    let painting = painter.painting();
    assert!(
        painting.contains("titanium-white 1.75, ultramarine 0.25"),
        "{painting}"
    );
    assert!(!painting.contains("sky"), "the file holds only pigments");

    // Kept for later passages, and a new recipe leaves older mixes alone.
    let warmer = json!({ "sky": { "yellow-ochre": 1 } });
    for (mixes, pigments, expected) in [
        (
            json!({}),
            json!({ "sky": 1 }),
            "\"titanium-white 0.75, ultramarine 0.25\"",
        ),
        (warmer, json!({ "sky": 1 }), "\"yellow-ochre 1\""),
        (
            json!({}),
            json!({ "a-pale-sky": 1 }),
            "\"titanium-white 0.875, ultramarine 0.125\"",
        ),
        (
            json!({}),
            json!({ "titanium-white": 3, "ultramarine": 1 }),
            "\"titanium-white 3, ultramarine 1\"",
        ),
    ] {
        let answer = painter.call("paint", passage(mixes, pigments));
        assert!(!answer.failed, "{}", answer.text);
        let painting = painter.painting();
        let last = painting.rsplit("<path").next().unwrap();
        assert!(last.contains(expected), "{last}");
    }

    let before = painter.painting();
    for (mixes, problem) in [
        (
            json!({ "a": { "b": 1 }, "b": { "a": 1 } }),
            "made from itself",
        ),
        (
            json!({ "ultramarine": { "ivory-black": 1 } }),
            "that is a pigment",
        ),
        (json!({ "a": { "mauve": 1 } }), "no tube or mix named mauve"),
        (json!({ "a": { "ivory-black": 0 } }), "must be above 0"),
        (json!({ "a": {} }), "name at least one"),
        (json!({ " ": { "ivory-black": 1 } }), "needs a name"),
    ] {
        let answer = painter.call("paint", passage(mixes, json!({ "ivory-black": 1 })));
        assert!(
            answer.failed && answer.text.contains(problem),
            "{}",
            answer.text
        );
    }
    assert_eq!(before, painter.painting());

    // The log keeps what was named in painted passages, as it was written.
    let log = fs::read_to_string(painter.file.with_extension("calls.jsonl")).unwrap();
    let named: Vec<Value> = log
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap()["mixes"].clone())
        .filter(|mixes| mixes.as_object().is_some_and(|m| !m.is_empty()))
        .collect();
    assert_eq!(named.len(), 2, "{log}");
    assert_eq!(named[0]["sky"]["titanium-white"], 3.0);
}

/// A stroke 100 mm long, 20 mm below the top for each step of `row`.
fn band(tool: &str, pigment: &str, row: u32) -> Value {
    let y = 20 * (row + 1);
    json!({ "passage": [{
        "tool": tool, "pigments": { pigment: 1 }, "load": 400,
        "strokes": [{ "points": [[50, y], [150, y]], "pressure": 1 }],
    }] })
}

/// The line of an answer that tells what is on the brushes.
fn brushes(answer: &Answer) -> String {
    let line = answer.text.lines().find_map(|line| {
        let line = line.strip_prefix("If you paint this: ").unwrap_or(line);
        (line.starts_with("On the brushes") || line.starts_with("All your")).then_some(line)
    });
    line.unwrap_or_else(|| panic!("no brushes in {}", answer.text))
        .to_owned()
}

fn hex(color: &str) -> [u8; 3] {
    [1, 3, 5].map(|at| u8::from_str_radix(&color[at..at + 2], 16).unwrap())
}

fn furthest(a: [u8; 3], b: [u8; 3]) -> u8 {
    a.iter().zip(b).map(|(a, b)| a.abs_diff(b)).max().unwrap()
}

#[test]
fn a_used_brush_tints_the_next_color_and_the_preview_shows_it() {
    let mut painter = Painter::start(20);
    let after_blue = painter.call("paint", band("round-hog 1", "ultramarine", 0));
    assert_eq!(
        brushes(&after_blue),
        "On the brushes: round-hog 1: ultramarine. The others are clean."
    );

    let white = band("round-hog 1", "titanium-white", 1);
    let preview = painter.call("preview", white.clone());
    let told = preview.text.split(" round-hog 1: ").nth(1).unwrap();
    let (told, mixed) = (hex(&told[..7]), {
        let at = told.find("not the ").unwrap() + 8;
        hex(&told[at..at + 7])
    });
    assert!(told[0] + 20 < mixed[0], "blue takes red away: {told:?}");

    // What was told is what the preview shows, at [100, 40] mm.
    let picture = preview.picture.as_ref().unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(picture.clone()))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let width = reader.next_frame(&mut pixels).unwrap().width as usize;
    let at = 3 * (40 * 3 * width + 100 * 3);
    assert!(furthest(told, pixels[at..at + 3].try_into().unwrap()) <= 1);

    // And what the file and the canvas then hold.
    let painted = painter.call("paint", white);
    assert_eq!(brushes(&preview), brushes(&painted));
    assert!(painted.text.contains("passage[0] starts tinted"));
    let painting = painter.painting();
    let last = painting.rsplit("<path").next().unwrap();
    let stroke = last.split("stroke=\"").nth(1).unwrap();
    assert_eq!(hex(stroke), told);
    assert!(last.contains("b:pigments=\"titanium-white 1\""), "{last}");
    let region = json!({ "region": { "left": 60, "top": 38, "width": 10, "height": 4 } });
    let probed = painter.call("probe", region).text;
    let color = hex(&probed[probed.find('#').unwrap()..]);
    assert!(
        furthest(color, told) < furthest(color, mixed),
        "the canvas has {color:?}, told {told:?}, mixed {mixed:?}"
    );
}

#[test]
fn one_call_cleans_several_brushes() {
    let mut painter = Painter::start(20);
    for (row, brush) in ["round-hog 1", "round-hog 2", "flat-hog 1"]
        .into_iter()
        .enumerate()
    {
        painter.call("paint", band(brush, "ultramarine", row as u32));
    }
    let both = json!({ "brushes": ["round-hog 1", "flat-hog 1", "round-hog 1"] });
    let cleaned = painter.call("clean", both);
    assert!(
        cleaned.text.starts_with("Cleaned 2 brushes."),
        "{}",
        cleaned.text
    );
    assert!(cleaned.text.contains("Turn 5 of 20."));
    assert_eq!(
        brushes(&cleaned),
        "On the brushes: round-hog 2: ultramarine. The others are clean."
    );
    let painting = painter.painting();
    assert!(painting.contains("b:brushes=\"round-hog 1, flat-hog 1\""));

    for (brush, tinted) in [("round-hog 1", false), ("round-hog 2", true)] {
        let answer = painter.call("paint", band(brush, "titanium-white", 4));
        assert_eq!(answer.text.contains("starts tinted"), tinted, "{brush}");
    }
    assert!(painter.painting().contains("b:start=\"120\""));
    let file = painter.file.to_str().unwrap();
    assert!(run(&["validate", file]).status.success());

    let before = painter.painting();
    let mut beside = band("round-hog 2", "titanium-white", 5);
    beside["passage"][0]["strokes"][0]["points"] = json!([[50, -40], [150, -40]]);
    for (tool, arguments, problem) in [
        ("clean", json!({ "brushes": [] }), "at least one"),
        (
            "clean",
            json!({ "brushes": ["round-hog 1", "mop 1"] }),
            "no brush named mop 1",
        ),
        ("paint", band("round-hog", "ivory-black", 5), "you have"),
        ("paint", band("round-hog 4", "ivory-black", 5), "you have"),
        ("paint", band("round-hog 0", "ivory-black", 5), "you have"),
        ("paint", beside, "wholly off the canvas"),
    ] {
        let answer = painter.call(tool, arguments);
        assert!(
            answer.failed && answer.text.contains(problem),
            "{}",
            answer.text
        );
    }
    assert_eq!(before, painter.painting());
}

/// A stroke without paint, straight down across [100, 20] mm.
fn bare(tool: &str) -> Value {
    json!({ "passage": [{
        "tool": tool, "strokes": [{ "points": [[100, 10], [100, 60]], "pressure": 1 }],
    }] })
}

#[test]
fn a_brush_without_paint_drags_wet_paint_and_leaves_dry_paint_alone() {
    let mut painter = Painter::start(20);
    painter.call("paint", band("round-hog 1", "ultramarine", 0));
    let region = json!({ "region": { "left": 98, "top": 18, "width": 4, "height": 4 } });
    let probed = painter.call("probe", region.clone()).text;
    assert!(
        probed.contains("100% of the paint on top is wet"),
        "{probed}"
    );

    let preview = painter.call("preview", bare("round-hog 2"));
    assert!(brushes(&preview).ends_with("round-hog 1: ultramarine. The others are clean."));
    let painted = painter.call("paint", bare("round-hog 2"));
    assert!(
        brushes(&painted).contains("round-hog 2: ultramarine, lifted from the canvas"),
        "{}",
        painted.text
    );
    let painting = painter.painting();
    let last = painting.rsplit("<path").next().unwrap();
    assert!(last.contains("b:load=\"0e0\"") && !last.contains("b:pigments"));
    assert!(last.contains("stroke-opacity"), "{last}");

    painter.call("wait", json!({ "minutes": 7200 }));
    let probed = painter.call("probe", region).text;
    assert!(probed.contains("100% is set"), "{probed}");
    let dry = painter.call("paint", bare("round-hog 3"));
    assert!(!brushes(&dry).contains("round-hog 3"), "{}", dry.text);

    let mut chosen = band("round-hog 1", "ultramarine", 1);
    chosen["passage"][0]["blend"] = json!(true);
    let refused = painter.call("paint", chosen);
    assert!(refused.failed && refused.text.contains("blends while it is wet"));
}

#[test]
fn brushes_can_be_cleaned_during_a_wait() {
    let mut painter = Painter::start(20);
    painter.call("paint", band("round-hog 1", "ultramarine", 0));
    let before = painter.painting();
    for odd in [
        json!({ "minutes": 0, "clean": ["round-hog 1"] }),
        json!({ "minutes": 60, "clean": ["mop 1"] }),
    ] {
        assert!(painter.call("wait", odd).failed);
    }
    assert!(painter.painting() == before);
    let waited = painter.call("wait", json!({ "minutes": 60, "clean": ["round-hog 1"] }));
    assert!(
        waited
            .text
            .starts_with("Cleaned 1 brush. The paint clock is at 1.0 h.")
    );
    assert_eq!(brushes(&waited), "All your brushes are clean.");
    assert!(
        painter
            .painting()
            .contains("<b:clean b:brushes=\"round-hog 1\" b:start=\"0\"/>")
    );
}

#[test]
fn without_constraints_the_painter_says_what_blends() {
    let mut painter = Painter::start_with(9, &["--no-constraints"]);
    painter.call("paint", band("round-hog", "ultramarine", 0));
    let mut white = band("round-hog", "titanium-white", 0);
    assert!(!painter.call("paint", white.clone()).failed);
    assert!(!painter.painting().contains("b:blends"));
    white["passage"][0]["blend"] = json!(true);
    assert!(!painter.call("paint", white).failed);
    assert_eq!(painter.painting().matches("b:blends=\"on\"").count(), 1);

    let mut covering = bare("round-hog");
    assert!(!painter.call("paint", covering.clone()).failed);
    covering["passage"][0]["blend"] = json!(false);
    assert!(
        painter
            .call("paint", covering)
            .text
            .contains("can only blend")
    );
}

#[test]
fn without_constraints_brushes_are_always_clean() {
    let tools = |painter: &mut Painter| painter.request("tools/list", json!({})).to_string();
    assert!(tools(&mut Painter::start(5)).contains("\"clean\""));

    let mut painter = Painter::start_with(5, &["--no-constraints"]);
    let offered = tools(&mut painter);
    assert!(
        !offered.contains("\"clean\"")
            && !offered.contains("choose_tubes")
            && !offered.contains("round-hog 1")
    );
    painter.call("paint", band("round-hog", "ultramarine", 0));
    let painted = painter.call("paint", band("round-hog", "titanium-white", 1));
    assert!(!painted.failed && !painted.text.contains("brushes"));
    assert!(
        painter
            .call("clean", json!({ "brushes": ["round-hog 1"] }))
            .failed
    );
    let wait = json!({ "minutes": 60, "clean": ["round-hog 1"] });
    assert!(painter.call("wait", wait).failed);
    let painting = painter.painting();
    assert!(!painting.contains("b:brush") && !painting.contains("b:clean"));
}

#[test]
fn a_painter_has_only_the_tubes_it_chose() {
    let mut painter = Painter::start_with(20, &[]);
    let blank = painter.painting();
    for tool in ["preview", "paint"] {
        let early = painter.call(tool, band("round-hog 1", "ultramarine", 0));
        assert!(early.failed && early.text.contains("choose your tubes first"));
    }

    let choose = |names: &[&str]| json!({ "tubes": names });
    for (names, problem) in [
        (&[][..], "name at least one"),
        (&["mauve"], "no tube named mauve"),
        (
            &[
                "titanium-white",
                "ultramarine",
                "cadmium-yellow",
                "yellow-ochre",
                "ivory-black",
                "burnt-umber",
                "burnt-sienna",
            ],
            "7 tubes, and you may have 6",
        ),
    ] {
        let answer = painter.call("choose_tubes", choose(names));
        assert!(
            answer.failed && answer.text.contains(problem),
            "{}",
            answer.text
        );
    }

    let first = ["titanium-white", "ultramarine", "titanium-white"];
    let chosen = painter.call("choose_tubes", choose(&first));
    assert!(
        chosen
            .text
            .starts_with("Your tubes: titanium-white, ultramarine. There is room for 4 more."),
        "{}",
        chosen.text
    );
    let red = || band("round-hog 1", "cadmium-red", 0);
    let mut hidden = band("round-hog 1", "rose", 0);
    hidden["mixes"] = json!({ "rose": { "titanium-white": 1, "cadmium-red": 1 } });
    for passage in [red(), hidden] {
        let refused = painter.call("paint", passage);
        assert!(refused.failed && refused.text.contains("no tube or mix named cadmium-red"));
    }
    assert_eq!(painter.painting(), blank);

    assert!(painter.call("choose_tubes", choose(&first)).failed);
    assert!(
        !painter
            .call("choose_tubes", choose(&["cadmium-red"]))
            .failed
    );
    assert!(!painter.call("paint", red()).failed);
    let kept = band("round-hog 2", "ultramarine", 1);
    assert!(!painter.call("paint", kept).failed);
    // Oil is no tube, and always there.
    let mut glaze = band("round-hog 3", "ultramarine", 2);
    glaze["passage"][0]["pigments"] = json!({ "ultramarine": 1, "linseed-oil": 8 });
    let answer = painter.call("paint", glaze);
    assert!(!answer.failed, "{}", answer.text);
    assert!(painter.painting().contains("linseed-oil 8"));
}

#[test]
fn slips_that_can_only_mean_one_thing_do_not_cost_a_passage() {
    let mut painter = Painter::start(20);
    // Far past every border, as a sweep to cover the canvas may go.
    let mut passage = stroke(json!([[-390, 50], [790, 50], [790, 590], [200, -290]]));
    passage["passage"][0]["pigments"] = json!({ "ultramarine": 1, "ivory-black": 0 });
    passage["passage"][0]["strokes"][0]["pressure"] = json!([1, 1.0001, 1.01, 0.5]);
    for tool in ["preview", "paint"] {
        let answer = painter.call(tool, passage.clone());
        assert!(!answer.failed, "{}", answer.text);
        assert!(answer.text.contains("Paints with 0 parts were left out."));
        assert!(answer.text.contains("was taken as 1"));
    }
    let painting = painter.painting();
    assert!(painting.contains("b:pigments=\"ultramarine 1\""));

    for (pointer, value) in [
        ("/passage/0/pigments", json!({ "ultramarine": 0 })),
        (
            "/passage/0/pigments",
            json!({ "ultramarine": 1, "ivory-black": -1 }),
        ),
        ("/passage/0/strokes/0/pressure", json!(1.02)),
        ("/passage/0/strokes/0/pressure", json!([1, 1, 1, -0.001])),
        ("/passage/0/strokes/0/points", json!([[20, 20], [20, 601]])),
        (
            "/passage/0/strokes/0/points",
            json!([[20, -100], [200, -100]]),
        ),
    ] {
        let mut wrong = passage.clone();
        *wrong.pointer_mut(pointer).unwrap() = value.clone();
        assert!(painter.call("paint", wrong).failed, "{pointer} {value}");
    }
    assert!(painter.painting() == painting);
}

#[test]
fn mixes_can_be_seen_for_nothing() {
    let mut painter = Painter::start(5);
    let before = painter.painting();
    let asked = json!({ "mixes": {
        "deep": { "ultramarine": 1, "ivory-black": 0 },
        "sky": { "titanium-white": 6, "deep": 1 },
    } });
    let shown = painter.call("mix", asked);
    assert!(!shown.failed, "{}", shown.text);
    assert!(shown.text.contains("This was free. Turn 1 of 5."));
    assert!(shown.text.contains("0 parts were left out"));
    assert!(painter.painting() == before);

    // Two swatches of 180 pixels with 12 around them. The numbers told are
    // the colors drawn.
    let mut reader = png::Decoder::new(std::io::Cursor::new(shown.picture.unwrap()))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let frame = reader.next_frame(&mut pixels).unwrap();
    assert_eq!((frame.width, frame.height), (396, 204));
    let sky = shown.text.split(" sky: ").nth(1).unwrap();
    let told: Vec<[u8; 3]> = sky
        .split('#')
        .skip(1)
        .take(3)
        .map(|c| hex(&format!("#{c}")))
        .collect();
    for (told, (x, y)) in told.iter().zip([(290, 50), (210, 150), (380, 150)]) {
        let at = 3 * (y * frame.width as usize + x);
        assert_eq!(told[..], pixels[at..at + 3]);
    }
    let [thick, over_light, over_dark] = told[..] else {
        panic!("{sky}")
    };
    assert!(
        over_light[1] > thick[1] && thick[1] > over_dark[1],
        "{told:?}"
    );

    // Nothing is kept, and only the painter's own paints can be tried.
    let sky = json!({ "mixes": { "pale": { "sky": 1 } } });
    assert!(painter.call("mix", sky).failed);
    let red = json!({ "mixes": { "rose": { "cadmium-red": 1 } } });
    assert!(
        painter
            .call("mix", red)
            .text
            .contains("no tube or mix named cadmium-red")
    );
    assert!(painter.call("mix", json!({ "mixes": {} })).failed);
    let many: serde_json::Map<_, _> = (0..13)
        .map(|n| (format!("m{n}"), json!({ "ultramarine": 1 })))
        .collect();
    assert!(painter.call("mix", json!({ "mixes": many })).failed);
}

#[test]
fn a_look_can_leave_out_color_or_detail() {
    let pixels = |picture: Vec<u8>| {
        let mut reader = png::Decoder::new(std::io::Cursor::new(picture))
            .read_info()
            .unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let frame = reader.next_frame(&mut pixels).unwrap();
        (pixels, frame.width as usize)
    };
    // The sharpest step between neighbors in a row.
    let steepest = |(pixels, width): &(Vec<u8>, usize)| {
        let rows = pixels.chunks(3 * width);
        let steps = rows.flat_map(|row| row.windows(4).map(|w| w[0].abs_diff(w[3])));
        steps.max().unwrap()
    };
    let mut painter = Painter::start(9);
    painter.call("paint", band("round-hog 1", "ultramarine", 2));
    let plain = pixels(painter.call("look", json!({})).picture.unwrap());
    let grays = painter.call("look", json!({ "as": "grays" }));
    assert!(grays.text.contains("in grays"));
    let grays = pixels(grays.picture.unwrap());
    assert!(grays.0.chunks(3).all(|p| p[0] == p[1] && p[1] == p[2]));
    let squint = pixels(
        painter
            .call("look", json!({ "as": "squint" }))
            .picture
            .unwrap(),
    );
    assert!(steepest(&squint) * 4 < steepest(&plain));
    assert!(painter.call("look", json!({ "as": "mirror" })).failed);
}

#[test]
fn a_fill_is_painted_as_it_was_previewed() {
    let mut painter = Painter::start(5);
    let fill = json!({
        "area": [[50, 50], [200, 50], [200, 150], [50, 150]],
        "directions": 20, "spacing": 12, "length": 60, "pressure": [0.9, 0.4],
    });
    let group = |fill: &Value| {
        json!({
            "tool": "round-hog 1", "pigments": { "ultramarine": 1 }, "load": 200, "fill": fill,
        })
    };
    let mut both = group(&fill);
    both["strokes"] = json!([{ "points": [[10, 10]], "pressure": 1 }]);
    let refused = painter.call("preview", json!({ "passage": [both] }));
    assert!(refused.failed && refused.text.contains("not both"));
    let mut thin = fill.clone();
    thin["spacing"] = json!(0);
    let refused = painter.call("preview", json!({ "passage": [group(&thin)] }));
    assert!(
        refused.text.contains("passage[0].fill.spacing"),
        "{}",
        refused.text
    );

    let blank = painter.call("look", json!({})).picture.unwrap();
    let preview = painter.call("preview", json!({ "passage": [group(&fill)] }));
    assert!(!preview.failed, "{}", preview.text);
    let painted = painter.call("paint", json!({ "passage": [{ "previewed": [0] }] }));
    assert!(!painted.failed, "{}", painted.text);
    let strokes = painter.painting().matches("<path").count();
    assert!(strokes > 8, "{strokes}");
    let look = painter.call("look", json!({})).picture.unwrap();
    let (shown, real) = (
        changed(&blank, &preview.picture.unwrap()),
        changed(&blank, &look),
    );
    assert!(shown.0.abs_diff(real.0) < 12 && shown.1.abs_diff(real.1) < 12);
    assert!(shown.0 >= 148 && shown.1 <= 602, "{shown:?}");
}

#[test]
fn a_fill_may_have_several_paints() {
    let mut painter = Painter::start(5);
    let fill = json!({
        "area": [[50, 50], [200, 50], [200, 150], [50, 150]], "directions": 20, "spacing": 12,
        "length": 40, "pressure": 0.9, "edge": true,
        "paints": [{ "sea": 1 }, { "sea": 1, "titanium-white": 1 }],
    });
    let mixes = json!({ "sea": { "ultramarine": 1, "titanium-white": 1 } });
    let mut group = json!({ "tool": "round-hog 1", "load": 200, "fill": fill });
    let call = |group: &Value| json!({ "mixes": mixes, "passage": [group] });
    let preview = painter.call("preview", call(&group));
    assert!(!preview.failed, "{}", preview.text);
    let painted = painter.call("paint", json!({ "passage": [{ "previewed": [0] }] }));
    assert!(!painted.failed, "{}", painted.text);
    let painting = painter.painting();
    let mut paints: Vec<&str> = painting.split("b:pigments=").skip(1).collect();
    paints
        .iter_mut()
        .for_each(|p| *p = p.split('"').nth(1).unwrap());
    let all = paints.len();
    paints.sort_unstable();
    paints.dedup();
    assert!(all > 8 && paints.len() == 2, "{all}: {paints:?}");

    group["pigments"] = json!({ "sea": 1 });
    let refused = painter.call("preview", call(&group));
    assert!(refused.failed && refused.text.contains("pigments or its fill paints"));
    group.as_object_mut().unwrap().remove("pigments");
    group["fill"]["paints"][1] = json!({ "mauve": 1 });
    let refused = painter.call("preview", call(&group)).text;
    assert!(
        refused.contains("passage[0].fill.paints: you have no tube or mix named mauve"),
        "{refused}"
    );
}

#[test]
fn groups_of_the_last_preview_can_be_used_again() {
    let again = |numbers: &[usize]| json!({ "previewed": numbers });
    let group = |pigments: Value, y: u32| {
        json!({
            "tool": "round-hog 1", "pigments": pigments, "load": 100,
            "strokes": [{ "points": [[50, y], [90, y]], "pressure": 1 }],
        })
    };
    let (sea, sand, wrong) = (
        group(json!({ "sea": 1 }), 50),
        group(json!({ "yellow-ochre": 1 }), 90),
        group(json!({ "mauve": 1 }), 130),
    );
    let mixes = json!({ "sea": { "ultramarine": 1, "titanium-white": 1 } });

    let mut painter = Painter::start(9);
    let early = painter.call("paint", json!({ "passage": [again(&[0])] }));
    assert!(early.failed && early.text.contains("no preview yet"));

    // Even a preview that failed is remembered, mixes and all.
    let draft = json!({ "mixes": mixes, "passage": [sea, wrong, sand] });
    assert!(painter.call("preview", draft).failed);
    let fixed = painter.call("preview", json!({ "passage": [again(&[2, 0])] }));
    assert!(!fixed.failed, "{}", fixed.text);
    assert!(fixed.text.contains("Its groups, 0 to 1,"));
    let beyond = painter.call("paint", json!({ "passage": [again(&[2])] }));
    assert!(beyond.failed && beyond.text.contains("no group 2; the last preview had 2"));

    // The same as writing it out.
    let paint = json!({ "passage": [again(&[0, 1]), group(json!({ "sea": 1 }), 170)] });
    assert!(!painter.call("paint", paint).failed);
    let mut other = Painter::start(9);
    let in_full =
        json!({ "mixes": mixes, "passage": [sand, sea, group(json!({ "sea": 1 }), 170)] });
    assert!(!other.call("paint", in_full).failed);
    let marks = |painting: String| painting.split_once("<path").unwrap().1.to_owned();
    assert_eq!(marks(painter.painting()), marks(other.painting()));
    let log = fs::read_to_string(painter.file.with_extension("calls.jsonl")).unwrap();
    assert!(log.lines().last().unwrap().contains("\"sea\""), "{log}");

    // A new recipe changes the color of groups used again.
    let deeper = json!({ "mixes": { "sea": { "ultramarine": 1 } }, "passage": [again(&[1])] });
    assert!(!painter.call("paint", deeper).failed);
    let painting = painter.painting();
    let last = painting.rsplit("<path").next().unwrap();
    assert!(last.contains("b:pigments=\"ultramarine 1\""), "{last}");

    let empty = json!({ "passage": [{ "tool": "round-hog 1", "load": 100 }] });
    let refused = painter.call("paint", empty).text;
    assert!(refused.contains("passage[0]: give it strokes or a fill"));
    let dab = json!([{ "points": [[100, 100]], "pressure": 1 }]);
    let odd = json!({ "passage": [{ "tool": "round-hog 1", "load": 100, "strokes": dab }] });
    assert!(
        painter
            .call("paint", odd)
            .text
            .contains("passage[0].pigments: name at least one")
    );
}

fn lines(pencil: &str, row: u32, pressure: Value) -> Value {
    json!({ "tool": pencil, "strokes": [
        { "points": [[10, row], [90, row]], "pressure": pressure },
    ] })
}

const DRAWING: [&str; 4] = ["--medium", "graphite", "--size", "100x80"];

#[test]
fn a_drawing_is_made_with_pencils_and_no_paint() {
    let mut painter = Painter::start_with(8, &DRAWING);
    let tools = painter.request("tools/list", json!({}));
    let tools = tools["tools"].as_array().unwrap();
    let names: Vec<_> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        ["paint", "preview", "look", "probe", "note", "finish"]
    );
    let paint = tools[0].to_string();
    assert!(paint.contains("\"ruled\"") && paint.contains("4b (a line 0.70 mm wide"));
    for of_paint in ["\"pigments\"", "\"load\"", "\"mixes\"", "\"paints\""] {
        assert!(!paint.contains(of_paint), "{of_paint}");
    }

    let mut ruled = lines("hb", 40, json!([0.2, 0.9]));
    ruled["ruled"] = json!(true);
    let drawn = painter.call(
        "paint",
        json!({ "passage": [lines("6b", 20, json!(0.8)), ruled] }),
    );
    assert!(!drawn.failed, "{}", drawn.text);
    assert!(drawn.text.starts_with("Drew 2 strokes."), "{}", drawn.text);
    assert!(!drawn.text.contains("brush"), "{}", drawn.text);
    let file = painter.painting();
    assert!(file.contains("viewBox=\"0 0 0.1 0.08\"") && file.contains("b:cell=\"0.0001\""));
    assert_eq!(file.matches("b:ruled=\"on\"").count(), 1);

    let dark = painter.call(
        "probe",
        json!({ "region": { "left": 20, "top": 19, "width": 50, "height": 2 } }),
    );
    assert!(dark.text.contains("Covered: "), "{}", dark.text);
    let bare = painter.call(
        "probe",
        json!({ "region": { "left": 20, "top": 60, "width": 50, "height": 2 } }),
    );
    assert!(bare.text.contains(": 0.0% on average"), "{}", bare.text);
}

#[test]
fn a_drawing_in_crayon_is_made_on_the_paper_that_was_asked_for() {
    let mut options = vec!["--medium", "conte", "--size", "100x80"];
    let mut painter = Painter::start_with(8, &options);
    let passage = json!({ "passage": [lines("conte-sanguine", 40, json!(0.8))] });
    let drawn = painter.call("paint", passage.clone());
    assert!(!drawn.failed, "{}", drawn.text);
    assert!(painter.painting().contains("b:support=\"laid-paper\""));

    options.extend(["--surface", "toned-paper"]);
    let mut painter = Painter::start_with(8, &options);
    let tools = painter.request("tools/list", json!({}));
    let paint = tools["tools"][0].to_string();
    assert!(
        paint.contains("Crayons: ") && paint.contains("its long edge is 25 mm long"),
        "{paint}"
    );
    let white = json!({ "tool": "conte-white", "tilt": 80, "lean": 90, "strokes": [
        { "points": [[20, 40], [80, 40]], "pressure": 1 },
    ] });
    let drawn = painter.call("paint", json!({ "passage": [white] }));
    assert!(!drawn.failed, "{}", drawn.text);
    assert!(painter.painting().contains("b:support=\"toned-paper\""));
    let picture = painter.call("look", json!({})).picture.unwrap();
    let bright = |y| (300..700).map(|x| pixel(&picture, x, y)[2]).sum::<i32>() / 400;
    assert!(
        bright(400) > bright(100) + 15,
        "{} {}",
        bright(400),
        bright(100)
    );
}

#[test]
fn a_surface_that_is_not_there_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("painting.svg");
    let output = bottega(&["studio", file.to_str().unwrap()])
        .args(["--turns", "3", "--surface", "slate"])
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(
        said.contains("no surface named slate") && said.contains("laid-paper"),
        "{said}"
    );
    assert!(!file.exists());
}

#[test]
fn a_drawing_refuses_brushes_and_paint() {
    let mut painter = Painter::start_with(8, &DRAWING);
    let brush = painter.call(
        "paint",
        json!({ "passage": [lines("round-hog 1", 20, json!(0.8))] }),
    );
    assert!(
        brush.failed
            && brush
                .text
                .contains("no pencil named round-hog 1; you have 2h")
    );
    let mut wet = lines("hb", 20, json!(0.8));
    wet["pigments"] = json!({ "ultramarine": 1 });
    let wet = painter.call("paint", json!({ "passage": [wet] }));
    assert!(
        wet.failed && wet.text.contains("a pencil takes no paint"),
        "{}",
        wet.text
    );
    assert!(!painter.painting().contains("<path"));

    let mut painter = Painter::start(5);
    let pencil = painter.call("paint", json!({ "passage": [lines("hb", 20, json!(0.8))] }));
    assert!(pencil.failed, "{}", pencil.text);
}

#[test]
fn a_pencil_preview_is_about_as_dark_as_the_drawing() {
    let mut painter = Painter::start_with(8, &DRAWING);
    let hatched = |tool: &str, left: u32| {
        json!({ "tool": tool, "fill": {
            "area": [[left, 10], [left + 30, 10], [left + 30, 70], [left, 70]],
            "directions": 90, "spacing": 1, "length": 60, "pressure": 0.8,
        } })
    };
    let passage = json!({ "passage": [hatched("2h", 10), hatched("6b", 60)] });
    let before = painter.call("preview", passage.clone()).picture.unwrap();
    let drawn = painter.call("paint", passage);
    assert!(!drawn.failed, "{}", drawn.text);
    // A preview without anything new shows the sheet in flat colors.
    let speck = json!({ "tool": "2h", "strokes": [{ "points": [[1, 1]], "pressure": 0.01 }] });
    let after = painter
        .call("preview", json!({ "passage": [speck] }))
        .picture
        .unwrap();
    let mean = |file: &[u8], left: usize| {
        let places = (0..40).flat_map(|x| (0..40).map(move |y| (left + x * 5, 200 + y * 11)));
        let sum: i32 = places.map(|(x, y)| pixel(file, x, y)[1]).sum();
        sum / 1600
    };
    for left in [160, 760] {
        let (before, after) = (mean(&before, left), mean(&after, left));
        assert!((before - after).abs() < 20, "{before} against {after}");
    }
    assert!(mean(&after, 160) > mean(&after, 760) + 20);
}

#[test]
fn a_leaning_pencil_shades_broadly_and_its_preview_shows_it() {
    let mut painter = Painter::start_with(8, &DRAWING);
    let shaded = |more: Value| {
        let mut group = json!({ "tool": "4b", "strokes": [
            { "points": [[10, 40], [90, 40]], "pressure": 1 },
        ] });
        group
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        json!({ "passage": [group] })
    };
    // How far from the line there is lead, in rows of the preview.
    let broad = |file: &[u8]| {
        let gray = |y| (300..700).map(|x| pixel(file, x, y)[1]).sum::<i32>() / 400;
        let paper = gray(200);
        (300..500).filter(|&y| gray(y) < paper - 4).count()
    };
    let leaning = shaded(json!({ "tilt": 78, "lean": 90 }));
    let [upright, side] = [shaded(json!({})), leaning.clone()]
        .map(|passage| broad(&painter.call("preview", passage).picture.unwrap()));
    assert!(side > 6 * upright && upright > 0, "{side} {upright}");
    let drawn = painter.call("paint", leaning);
    assert!(!drawn.failed, "{}", drawn.text);
    assert!(
        painter
            .painting()
            .contains("b:tilt=\"0 78\" b:lean=\"0 90\"")
    );
    for (more, wrong) in [
        (json!({ "tilt": 30 }), "give both or neither"),
        (json!({ "angle": 30 }), "a pencil has no edge"),
    ] {
        let refused = painter.call("paint", shaded(more));
        assert!(
            refused.failed && refused.text.contains(wrong),
            "{}",
            refused.text
        );
    }
}

#[test]
fn dense_graphite_shines_under_the_sheen_light_and_light_lines_hardly_do() {
    let mut painter = Painter::start_with(20, &DRAWING);
    let shaded = |tool: &str, left: u32, pressure: f64| {
        let strokes: Vec<Value> = (0..50)
            .map(|index| {
                let y = 20.0 + 0.3 * f64::from(index);
                json!({ "points": [[left, y], [left + 20, y]], "pressure": pressure })
            })
            .collect();
        json!({ "tool": tool, "strokes": strokes })
    };
    let passage = json!({ "passage": [shaded("hb", 10, 0.15), shaded("6b", 60, 1.0)] });
    let drawn = painter.call("paint", passage);
    assert!(!drawn.failed, "{}", drawn.text);
    let mean = |painter: &mut Painter, light: &str, left: u32, top: u32| {
        let region = json!({ "left": left + 5, "top": top, "width": 8, "height": 8 });
        let seen = painter.call("look", json!({ "light": light, "region": region }));
        let mut reader = png::Decoder::new(std::io::Cursor::new(seen.picture.unwrap()))
            .read_info()
            .unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut pixels).unwrap();
        pixels.iter().map(|&v| f64::from(v)).sum::<f64>() / pixels.len() as f64
    };
    // Against the bare paper beside it, which each light shows at a brightness of its own.
    let mut against = |light: &str, left: u32| {
        mean(&mut painter, light, left, 23) / mean(&mut painter, light, left, 60)
    };
    let [faint, dense] = [10, 60].map(|left| against("sheen", left) / against("standard", left));
    assert!(
        dense > 2.0 && (0.9..1.1).contains(&faint),
        "{dense} {faint}"
    );
    // A matte lead shines less in the same place.
    let mut other = Painter::start_with(20, &DRAWING);
    let drawn = other.call("paint", json!({ "passage": [shaded("matte-8b", 60, 1.0)] }));
    assert!(!drawn.failed, "{}", drawn.text);
    let [shiny, matte] = [&mut painter, &mut other].map(|painter| mean(painter, "sheen", 60, 23));
    assert!(matte < 0.75 * shiny, "{matte} {shiny}");
    // From elsewhere it stays black: 8B gives back 4.8%, which is 61 in sRGB.
    let black = mean(&mut painter, "standard", 60, 23);
    assert!(black < 75.0, "{black}");

    let mut oil = Painter::start(2);
    let refused = oil.call("look", json!({ "light": "sheen" }));
    assert!(
        refused.failed && refused.text.contains("no light named sheen"),
        "{}",
        refused.text
    );
}
