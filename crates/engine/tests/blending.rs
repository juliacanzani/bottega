//! Wet paint under the brush: what it lifts, carries and lays down again.

use bottega_engine::{Canvas, Kind, Library, Performance, perform};
use bottega_score::{Painting, parse};

const DAY: f64 = 86400.0;
const DOWN: &str = "M 0.03 0.006 v 0.028";

fn library() -> Library {
    let mut library = Library::default();
    macro_rules! add {
        ($kind:expr, $folder:literal, $($name:literal),*) => {$(
            let text = include_str!(concat!("../../../configs/", $folder, "/", $name, ".toml"));
            library.add($kind, $name, text).unwrap();
        )*};
    }
    add!(Kind::Tool, "tools", "round-hog", "flat-hog");
    add!(Kind::Medium, "media", "oil");
    add!(Kind::Surface, "surfaces", "primed-canvas");
    add!(
        Kind::Pigment,
        "pigments",
        "ultramarine",
        "cadmium-red",
        "titanium-white"
    );
    library
}

/// Path, pigments (none for a brush that is not loaded), load in cubic meters,
/// number of the brush, and start.
type Stroke<'a> = (&'a str, &'a str, f64, u32, f64);

/// A 60 by 40 mm painting with constraints on.
fn painting(tool: &str, cell: f64, strokes: &[Stroke]) -> Painting {
    let marks: String = strokes
        .iter()
        .map(|(path, pigments, load, brush, start)| {
            let paint = if pigments.is_empty() {
                String::new()
            } else {
                format!("b:pigments=\"{pigments}\"")
            };
            format!(
                "<path d=\"{path}\" b:tool=\"{tool}\" b:brush=\"{brush}\" {paint} \
                 b:load=\"{load}\" b:pressure=\"0 1\" b:start=\"{start}\"/>"
            )
        })
        .collect();
    parse(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:b=\"urn:bottega:painting:1\" \
         viewBox=\"0 0 0.06 0.04\" b:engine=\"0\" b:support=\"primed-canvas\" b:medium=\"oil\" \
         b:seed=\"1\" b:constraints=\"on\" b:cell=\"{cell}\">{marks}</svg>"
    ))
    .unwrap()
}

/// Mean color of a 2 mm square around a place.
fn color(canvas: &Canvas, x: f64, y: f64) -> [f32; 3] {
    let reach = (0.001 / canvas.cell) as usize;
    let (column, row) = ((x / canvas.cell) as usize, (y / canvas.cell) as usize);
    let mut sum = [0.0; 3];
    let mut count = 0.0;
    for row in row - reach..=row + reach {
        for column in column - reach..=column + reach {
            for (sum, band) in sum
                .iter_mut()
                .zip(canvas.color(row * canvas.columns + column))
            {
                *sum += band;
            }
            count += 1.0;
        }
    }
    sum.map(|band| band / count)
}

/// Performs strokes, and gives the volume left on brush 1 too.
fn run(painting: &Painting) -> (Canvas, f64) {
    let library = library();
    let mut performance = Performance::new(&painting.header, &library).unwrap();
    for mark in &painting.marks {
        performance.add(mark).unwrap();
    }
    let held = performance
        .brushes()
        .used()
        .find(|((_, number), _)| *number == 1);
    let volume = held.map_or(0.0, |(_, held)| held.volume());
    (perform(painting, &library).unwrap(), volume)
}

/// A wet stripe across the top, blue on the left and red on the right, and a
/// clean flat brush drawn down through the middle of it some time later.
fn through_a_split_stripe(later: f64) -> (Canvas, f64) {
    run(&painting(
        "flat-hog",
        2e-4,
        &[
            ("M 0.014 0.012 H 0.0285", "ultramarine 1", 1.5e-7, 2, 0.0),
            ("M 0.046 0.012 H 0.0315", "cadmium-red 1", 1.5e-7, 3, 0.0),
            (DOWN, "", 0.0, 1, later),
        ],
    ))
}

#[test]
fn a_clean_brush_carries_two_colors_apart() {
    let (canvas, held) = through_a_split_stripe(0.0);
    let (left, right) = (color(&canvas, 0.026, 0.021), color(&canvas, 0.034, 0.021));
    assert!(left[2] > 1.3 * left[0], "no blue trail: {left:?}");
    assert!(right[0] > 1.3 * right[2], "no red trail: {right:?}");
    assert!(held > 0.0, "the brush came out clean");
}

#[test]
fn a_brush_lifts_less_as_paint_sets_and_nothing_once_it_has() {
    let held: Vec<f64> = [0.0, 1.2, 10.0]
        .iter()
        .map(|days| through_a_split_stripe(days * DAY).1)
        .collect();
    assert!(held[1] < 0.9 * held[0] && held[1] > 0.0, "{held:?}");
    assert_eq!(held[2], 0.0);
    let (dry, _) = through_a_split_stripe(10.0 * DAY);
    let bare = run(&painting("flat-hog", 2e-4, &[])).0;
    assert_eq!(color(&dry, 0.03, 0.025), color(&bare, 0.03, 0.025));
}

#[test]
fn a_clean_brush_on_bare_canvas_leaves_nothing_and_stays_clean() {
    let (canvas, held) = run(&painting("round-hog", 2e-4, &[(DOWN, "", 0.0, 1, 0.0)]));
    assert_eq!((canvas.paint_volume(), held), (0.0, 0.0));
}

#[test]
fn no_paint_is_made_or_lost() {
    // All of it on the canvas, with plenty of crossing.
    let strokes = [
        ("M 0.01 0.012 h 0.04", "ultramarine 1", 2e-7, 1, 0.0),
        ("M 0.01 0.02 h 0.04", "titanium-white 1", 2e-7, 2, 0.0),
        ("M 0.02 0.01 v 0.02", "", 0.0, 1, 0.0),
        ("M 0.03 0.01 v 0.02", "", 0.0, 1, 0.0),
        ("M 0.04 0.01 v 0.02", "", 0.0, 1, 0.0),
        ("M 0.01 0.01 L 0.05 0.03", "", 0.0, 1, 0.0),
    ];
    let painting = painting("round-hog", 2e-4, &strokes);
    let library = library();
    let mut performance = Performance::new(&painting.header, &library).unwrap();
    for mark in &painting.marks {
        performance.add(mark).unwrap();
    }
    let held: f64 = performance.brushes().used().map(|(_, h)| h.volume()).sum();
    let total = performance.canvas().paint_volume() + held;
    assert!((total / 4e-7 - 1.0).abs() < 1e-4, "{total}");
}

#[test]
fn smaller_cells_do_not_lift_more() {
    let held = |cell| {
        let strokes = [
            ("M 0.01 0.02 h 0.04", "ultramarine 1", 2e-7, 2, 0.0),
            (DOWN, "", 0.0, 1, 0.0),
        ];
        run(&painting("flat-hog", cell, &strokes)).1
    };
    let (coarse, fine) = (held(3e-4), held(1e-4));
    assert!((coarse / fine - 1.0).abs() < 0.1, "{coarse} against {fine}");
}

#[test]
fn paint_still_blends_after_many_strokes_over_one_place() {
    // What a clean brush lifts after another has gone over the place.
    let lifted_after = |passes: usize| {
        let mut strokes = vec![("M 0.01 0.02 h 0.04", "ultramarine 1", 4e-7, 2, 0.0)];
        strokes.extend(vec![(DOWN, "titanium-white 1", 1e-8, 3, 0.0); passes]);
        strokes.push((DOWN, "", 0.0, 1, 0.0));
        run(&painting("round-hog", 2e-4, &strokes)).1
    };
    let (first, last) = (lifted_after(0), lifted_after(10));
    assert!(last > 0.7 * first, "{last} against {first}");
}

#[test]
fn without_constraints_each_mark_says_whether_it_blends() {
    let strokes = [
        ("M 0.01 0.02 h 0.04", "ultramarine 1", 2e-7, 1, 0.0),
        (DOWN, "titanium-white 1", 2e-7, 2, 400.0 * DAY),
    ];
    let whiteness = |blends| {
        let mut painting = painting("round-hog", 2e-4, &strokes);
        painting.header.constraints = false;
        for mark in &mut painting.marks {
            mark.brush = None;
            mark.blends = blends;
        }
        color(&perform(&painting, &library()).unwrap(), 0.03, 0.03)[0]
    };
    assert!(whiteness(true) < 0.8 * whiteness(false));
}
