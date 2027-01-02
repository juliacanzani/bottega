//! Wet paint under the brush: what it lifts, carries and lays down again.

use bottega_engine::{Canvas, Kind, Library, Performance, perform};
use bottega_score::{Angle, Lean, Painting, parse};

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
    add!(
        Kind::Tool,
        "tools",
        "round-hog",
        "small-round-hog",
        "flat-hog",
        "soft-blender",
        "large-soft-blender"
    );
    add!(Kind::Medium, "media", "oil");
    add!(Kind::Surface, "surfaces", "primed-canvas");
    add!(
        Kind::Pigment,
        "pigments",
        "ultramarine",
        "cadmium-red",
        "titanium-white",
        "linseed-oil"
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
fn a_brush_run_along_an_edge_softens_it_a_little_more_each_time() {
    let there = "M 0.006 0.02 H 0.054";
    let back = "M 0.054 0.02 H 0.006";
    // How red the paint is, from 0 to 1, a way into the blue: near both ends of
    // the strokes and in the middle.
    let red = |passes: usize, into: f64| {
        let mut strokes = vec![
            ("M 0 0.014 H 0.06", "ultramarine 1", 4e-7, 2, 0.0),
            ("M 0 0.026 H 0.06", "cadmium-red 1", 4e-7, 3, 0.0),
        ];
        strokes.extend((0..passes).map(|k| ([there, back][k % 2], "", 0.0, 1, 0.0)));
        let (canvas, _) = run(&painting("round-hog", 2e-4, &strokes));
        [0.01, 0.03, 0.05].map(|x| {
            let [red, _, blue] = color(&canvas, x, 0.02 - into);
            red / (red + blue)
        })
    };
    let (none, once, often) = (red(0, 0.0015), red(1, 0.0015), red(8, 0.0015));
    // The first pass drags streaks of red along, and the way back drags them again,
    // so single places may lose some of it.
    let mean = |red: [f32; 3]| red.iter().sum::<f32>() / 3.0;
    assert!(
        mean(often) > mean(once) && (0..3).all(|at| often[at] > none[at] + 0.05),
        "{none:?} {once:?} {often:?}"
    );
    // Far into the blue hardly any arrives, at the ends of the strokes as little as
    // in the middle: the brush was not turned over between passes.
    let (bare, far) = (red(0, 0.005), red(8, 0.005));
    for at in 0..3 {
        let (near, far) = (often[at] - none[at], far[at] - bare[at]);
        assert!(
            far < 0.5 * near,
            "{near} near the edge and {far} far from it"
        );
    }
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
        ("M 0.02 0.016 h 0", "", 0.0, 1, 0.0),
        ("M 0.04 0.016 h 0", "titanium-white 1", 2e-7, 3, 0.0),
    ];
    let mut painting = painting("round-hog", 2e-4, &strokes);
    // Some of them with the brush on its side.
    for mark in painting.marks.iter_mut().skip(2).step_by(2) {
        let way = Angle::new(vec![(0.0, 60.0)]).unwrap();
        mark.lean = Lean::new(vec![(0.0, 70.0)], way);
    }
    let library = library();
    let mut performance = Performance::new(&painting.header, &library).unwrap();
    for mark in &painting.marks {
        performance.add(mark).unwrap();
    }
    let held: f64 = performance.brushes().used().map(|(_, h)| h.volume()).sum();
    let total = performance.canvas().paint_volume() + held;
    assert!((total / 6e-7 - 1.0).abs() < 1e-4, "{total}");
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
fn a_soft_brush_evens_out_an_edge_and_loses_no_paint() {
    let bands = [
        (
            "M 0.008 0.014 h 0.044",
            "ultramarine 1, titanium-white 3",
            3e-7,
            2,
            0.0,
        ),
        ("M 0.008 0.026 h 0.044", "titanium-white 1", 3e-7, 3, 0.0),
    ];
    // Small circles along the edge, half a brush's width apart.
    let circles: Vec<String> = (0..=24)
        .map(|k| {
            let (sin, cos) = (f64::from(k) * std::f64::consts::FRAC_PI_4).sin_cos();
            let along = 0.018 + 0.009 * f64::from(k) / 8.0 - 0.005 * cos;
            format!("{along} {}", 0.02 + 0.005 * sin)
        })
        .collect();
    let circles = format!("M {}", circles.join(" L "));
    // Steepest change from one millimeter to the next, going down.
    let steepest = |canvas: &Canvas| {
        let down: Vec<f32> = (14..28)
            .map(|y| color(canvas, 0.03, f64::from(y) / 1e3)[0])
            .collect();
        down.windows(2)
            .map(|p| (p[1] - p[0]).abs())
            .fold(0.0, f32::max)
    };
    let mut painting = painting("round-hog", 2e-4, &bands);
    let (before, _) = run(&painting);
    let mut blend = painting.marks[0].clone();
    (blend.tool, blend.brush) = ("soft-blender".to_owned(), Some(1));
    (blend.pigments, blend.load) = (Vec::new(), 0.0);
    blend.path = bottega_score::BezPath::from_svg(&circles).unwrap();
    painting.marks.push(blend);
    let (after, held) = run(&painting);
    let (sharp, soft) = (steepest(&before), steepest(&after));
    assert!(soft < 0.6 * sharp, "{soft} against {sharp}");
    let total = (after.paint_volume() + held) / before.paint_volume();
    assert!((total - 1.0).abs() < 1e-3, "{total}");
}

#[test]
fn a_wide_brush_paints_the_same_on_one_core_or_many_and_loses_no_paint() {
    let strokes = [
        ("M 0.01 0.012 h 0.04", "ultramarine 1", 3e-7, 2, 0.0),
        ("M 0.01 0.026 h 0.04", "titanium-white 1", 3e-7, 3, 0.0),
    ];
    let mut painting = painting("round-hog", 2e-4, &strokes);
    let before = run(&painting).0.paint_volume();
    let mut blend = painting.marks[0].clone();
    (blend.tool, blend.brush) = ("large-soft-blender".to_owned(), Some(1));
    (blend.pigments, blend.load) = (Vec::new(), 0.0);
    blend.path = bottega_score::BezPath::from_svg("M 0.027 0.014 L 0.033 0.024").unwrap();
    painting.marks.push(blend);
    let on = |cores| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(cores).build();
        pool.unwrap().install(|| run(&painting))
    };
    let ((one, held), (many, _)) = (on(1), on(3));
    for index in 0..one.columns * one.rows {
        assert_eq!(one.thickness(index), many.thickness(index));
        assert_eq!(one.color(index), many.color(index));
    }
    assert!(held > 0.0);
    let total = (one.paint_volume() + held) / before;
    assert!((total - 1.0).abs() < 1e-3, "{total}");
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

/// Blue paint, and a clean brush drawn down across it, or none. Every pigment may be given
/// another stiffness than its own, in pascals.
fn over_blue(tool: Option<&str>, bears: Option<f32>) -> Canvas {
    let blue = "ultramarine 1, titanium-white 4";
    let mut strokes: Vec<Stroke> = [
        "M 0 0.005 H 0.06",
        "M 0 0.013 H 0.06",
        "M 0 0.021 H 0.06",
        "M 0 0.029 H 0.06",
        "M 0 0.037 H 0.06",
    ]
    .map(|path| (path, blue, 1.2e-7, 2, 0.0))
    .into();
    if tool.is_some() {
        strokes.push((DOWN, "", 0.0, 1, 0.0));
    }
    let mut painting = painting("round-hog", 2e-4, &strokes);
    if let (Some(tool), Some(mark)) = (tool, painting.marks.get_mut(5)) {
        mark.tool = tool.to_owned();
    }
    let mut library = library();
    if let Some(bears) = bears {
        for pigment in library.pigments.values_mut().filter(|p| !p.is_liquid()) {
            pigment.yield_stress = bears;
        }
    }
    perform(&painting, &library).unwrap()
}

/// A thick thin line of red over blue paint, and some time later a clean brush
/// drawn down across it, or none.
fn over_a_ridge(tool: Option<&str>, later: f64) -> (Canvas, f64) {
    over_a_line("cadmium-red 1", tool, later)
}

/// The same with a line of any paint.
fn over_a_line(line: &str, tool: Option<&str>, later: f64) -> (Canvas, f64) {
    let blue = "ultramarine 1, titanium-white 4";
    let mut strokes = vec![
        ("M 0 0.005 H 0.06", blue, 1.2e-7, 2, 0.0),
        ("M 0 0.013 H 0.06", blue, 1.2e-7, 2, 0.0),
        ("M 0 0.021 H 0.06", blue, 1.2e-7, 2, 0.0),
        ("M 0 0.029 H 0.06", blue, 1.2e-7, 2, 0.0),
        ("M 0 0.037 H 0.06", blue, 1.2e-7, 2, 0.0),
        ("M 0.01 0.016 H 0.05", line, 6e-8, 3, 0.0),
    ];
    if tool.is_some() {
        strokes.push((DOWN, "", 0.0, 1, later));
    }
    let mut painting = painting("round-hog", 2e-4, &strokes);
    painting.marks[5].tool = "small-round-hog".to_owned();
    if let (Some(tool), Some(mark)) = (tool, painting.marks.get_mut(6)) {
        mark.tool = tool.to_owned();
    }
    run(&painting)
}

/// Mean thickness of the paint on a 2 mm square around a place, in meters.
fn thickness(canvas: &Canvas, x: f64, y: f64) -> f64 {
    let (column, row) = ((x / canvas.cell) as usize, (y / canvas.cell) as usize);
    let cells = (row - 5..=row + 5).flat_map(|r| (column - 5..=column + 5).map(move |c| (r, c)));
    let sum: f32 = cells
        .map(|(row, column)| canvas.thickness(row * canvas.columns + column))
        .sum();
    f64::from(sum) / 121.0
}

#[test]
fn a_clean_brush_pulls_a_wet_ridge_down_and_onward_but_never_back() {
    let (before, _) = over_a_ridge(None, 0.0);
    let (after, _) = over_a_ridge(Some("round-hog"), 0.0);
    let stands = |canvas: &Canvas| thickness(canvas, 0.03, 0.016) - thickness(canvas, 0.055, 0.016);
    let (high, low) = (stands(&before), stands(&after));
    assert!(low < 0.75 * high, "{low} against {high}");
    // Red arrives farther on, and lies on the blue more than it mixes with it.
    let red = |canvas: &Canvas, y: f64| {
        let [red, _, blue] = color(canvas, 0.03, y);
        red / blue
    };
    let (was, is) = (red(&before, 0.022), red(&after, 0.022));
    assert!(is > 2.0 * was, "{is} against {was}");
    // The hairs thin the blue there, so it is held against a line of blue in its place.
    let (plain, _) = over_a_line("ultramarine 1, titanium-white 4", Some("round-hog"), 0.0);
    let (was, is) = (red(&plain, 0.01), red(&after, 0.01));
    assert!((is / was - 1.0).abs() < 0.05, "{is} against {was}");
}

#[test]
fn a_dry_ridge_stays() {
    let (before, _) = over_a_ridge(None, 0.0);
    let (after, held) = over_a_ridge(Some("round-hog"), 400.0 * DAY);
    assert_eq!(held, 0.0);
    assert_eq!(
        thickness(&after, 0.03, 0.016),
        thickness(&before, 0.03, 0.016)
    );
}

#[test]
fn finer_hairs_keep_more_of_what_they_lift() {
    let held = |width: &str| {
        let text = include_str!("../../../configs/tools/round-hog.toml");
        let line = text.lines().find(|l| l.starts_with("hair_width")).unwrap();
        let text = text.replace(line, &format!("hair_width = {width}"));
        let mut library = library();
        library.add(Kind::Tool, "fine", &text).unwrap();
        let strokes = [
            ("M 0.01 0.02 h 0.04", "ultramarine 1", 2e-7, 2, 0.0),
            (DOWN, "", 0.0, 1, 0.0),
        ];
        let mut painting = painting("round-hog", 2e-4, &strokes);
        painting.marks[1].tool = "fine".to_owned();
        let mut performance = Performance::new(&painting.header, &library).unwrap();
        for mark in &painting.marks {
            performance.add(mark).unwrap();
        }
        let brushes = performance.brushes();
        let brush = brushes.used().find(|((_, number), _)| *number == 1);
        brush.unwrap().1.volume()
    };
    let (coarse, fine) = (held("2.0e-4"), held("5.0e-5"));
    assert!(fine > 1.2 * coarse, "{fine} against {coarse}");
}

/// How much the paint's thickness varies across the middle of the brush's track, from
/// place to place along a row, in meters.
fn furrows(canvas: &Canvas) -> f64 {
    let row = (0.02 / canvas.cell) as usize;
    let at = |x: f64| (x / canvas.cell) as usize;
    let line: Vec<f64> = (at(0.0265)..at(0.0335))
        .map(|column| f64::from(canvas.thickness(row * canvas.columns + column)))
        .collect();
    line.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f64>() / line.len() as f64
}

#[test]
fn a_clean_hog_brush_cuts_furrows_that_only_stiff_paint_keeps() {
    // Against what the marks beneath already leave.
    let of = |tool, bears| {
        furrows(&over_blue(Some(tool), Some(bears))) - furrows(&over_blue(None, Some(bears)))
    };
    let firm = of("round-hog", 450.0);
    let soft_hair = of("soft-blender", 450.0);
    assert!(firm > 3.0 * soft_hair, "{firm} against {soft_hair}");
    let soft_paint = of("round-hog", 5.0);
    assert!(firm > 1.5 * soft_paint, "{firm} against {soft_paint}");
}

#[test]
fn paint_spills_out_at_the_sides_of_a_clean_hog_brush() {
    let after = over_blue(Some("flat-hog"), Some(450.0));
    let before = over_blue(None, Some(450.0));
    let gained = |x: f64| {
        let row = |y: f64| (y / after.cell) as usize;
        let column = (x / after.cell) as usize;
        let rows = row(0.015)..row(0.03);
        let count = rows.len() as f32;
        let gain = rows.map(|r| {
            let index = r * after.columns + column;
            after.thickness(index) - before.thickness(index)
        });
        gain.sum::<f32>() / count
    };
    for from in [0.0234, 0.0358] {
        let beside = (0..8).map(|k| gained(from + 1e-4 * f64::from(k)));
        let most = beside.fold(0.0, f32::max);
        assert!(most > 3.0e-6, "{most} beside {from}");
    }
}

/// One stroke of a paint.
fn thinned(paint: &str) -> Canvas {
    let painting = painting(
        "round-hog",
        1e-4,
        &[("M 0.01 0.02 h 0.04", paint, 1e-7, 1, 0.0)],
    );
    perform(&painting, &library()).unwrap()
}

#[test]
fn oil_makes_paint_transparent_and_lets_its_brush_marks_sink() {
    let strokes = ["ultramarine 1", "ultramarine 1, linseed-oil 2"];
    let [tube, oiled] = strokes.map(thinned);
    let volume = oiled.paint_volume() / tube.paint_volume();
    assert!((volume - 1.0).abs() < 0.01, "{volume}");
    // More of the pale ground comes through.
    let blue = |canvas: &Canvas| color(canvas, 0.025, 0.02)[2];
    assert!(blue(&oiled) > 1.5 * blue(&tube));
    // How uneven the surface is from one cell to the next across the stroke.
    let rough = |canvas: &Canvas| {
        let height = |row: usize| {
            let index = row * canvas.columns + 250;
            canvas.support[index] + canvas.thickness(index)
        };
        (185..215)
            .map(|row| (height(row - 1) - 2.0 * height(row) + height(row + 1)).abs())
            .sum::<f32>()
    };
    let (held, sunk) = (rough(&tube), rough(&oiled));
    assert!(sunk < 0.5 * held, "{sunk} against {held}");
}

#[test]
fn oil_alone_can_be_laid() {
    let oil = thinned("linseed-oil 1");
    assert!(oil.paint_volume() > 0.0);
    let bare = color(&oil, 0.005, 0.005);
    let under = color(&oil, 0.025, 0.02);
    for (bare, under) in bare.into_iter().zip(under) {
        assert!((under / bare - 1.0).abs() < 0.03, "{under} against {bare}");
    }
}

const DAB: &str = "M 0.03 0.02 h 0";

/// Mean thickness in the middle of a dab and in a band at its rim, in meters.
fn middle_and_rim(canvas: &Canvas) -> (f64, f64) {
    let mut sums = [(0.0, 0.0); 2];
    for index in 0..canvas.columns * canvas.rows {
        let (x, y) = (index % canvas.columns, index / canvas.columns);
        let [x, y] = [x, y].map(|k| (k as f64 + 0.5) * canvas.cell);
        let away = (x - 0.03).hypot(y - 0.02);
        let band = match away {
            away if away < 0.003 => 0,
            away if (0.0042..0.0062).contains(&away) => 1,
            _ => continue,
        };
        sums[band].0 += f64::from(canvas.thickness(index));
        sums[band].1 += 1.0;
    }
    let [middle, rim] = sums.map(|(sum, count)| sum / count);
    (middle, rim)
}

#[test]
fn a_dab_squeezes_soft_paint_out_to_its_rim_and_stiff_paint_less() {
    let dab = |paint: &str| {
        let strokes = [(DAB, paint, 3e-7, 1, 0.0)];
        let (canvas, _) = run(&painting("round-hog", 1e-4, &strokes));
        let (middle, rim) = middle_and_rim(&canvas);
        rim / middle
    };
    let (stiff, soft) = (
        dab("titanium-white 1"),
        dab("titanium-white 1, linseed-oil 2"),
    );
    assert!(soft > 1.3 * stiff, "{soft} {stiff}");
}

#[test]
fn a_dab_keeps_its_color_on_wet_paint() {
    let under = ("M 0.01 0.02 h 0.04", "ultramarine 1", 3e-7, 1, 0.0);
    let (canvas, _) = run(&painting(
        "round-hog",
        1e-4,
        &[under, (DAB, "titanium-white 1", 3e-7, 2, 0.0)],
    ));
    let [red, _, blue] = color(&canvas, 0.03, 0.02);
    assert!(red > 0.5 * blue, "{red} {blue}");
}

#[test]
fn a_loaded_brush_raises_the_edges_of_its_stroke() {
    let white = "titanium-white 1";
    let across = |stroke: (&str, &str, f64, u32, f64)| {
        let (canvas, _) = run(&painting("flat-hog", 2e-4, &[stroke]));
        // Thickest place of the outer millimeter and a half on each side, and the mean
        // between them, along the middle of the stroke.
        let at = |y: f64| {
            let row = (y / canvas.cell) as usize;
            let sum: f32 = (125..175)
                .map(|column| canvas.thickness(row * canvas.columns + column))
                .sum();
            f64::from(sum) / 50.0
        };
        let rows = |from: f64, to: f64| {
            let count = ((to - from) / canvas.cell).round() as usize;
            (0..count).map(move |k| from + (k as f64 + 0.5) * canvas.cell)
        };
        let most = |from: f64, to: f64| rows(from, to).map(at).fold(0.0, f64::max);
        let middle = rows(0.017, 0.023).map(at).sum::<f64>() / rows(0.017, 0.023).count() as f64;
        (most(0.0135, 0.0155), most(0.0245, 0.0265), middle)
    };
    let (left, right, middle) = across(("M 0.01 0.02 H 0.05", white, 4e-7, 1, 0.0));
    assert!(left > middle && right > middle, "{left} {right} {middle}");
}
