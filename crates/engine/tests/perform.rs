use bottega_engine::{Canvas, Kind, Library, perform, track_width};
use bottega_score::{Angle, Cleaning, Lean, Painting, Pressure, parse};

fn library() -> Library {
    let mut library = Library::default();
    for (kind, name, toml) in [
        (
            Kind::Tool,
            "round-hog",
            include_str!("../../../configs/tools/round-hog.toml"),
        ),
        (
            Kind::Tool,
            "flat-hog",
            include_str!("../../../configs/tools/flat-hog.toml"),
        ),
        (
            Kind::Tool,
            "hairline",
            include_str!("../../../configs/tools/hairline.toml"),
        ),
        (
            Kind::Medium,
            "oil",
            include_str!("../../../configs/media/oil.toml"),
        ),
        (
            Kind::Surface,
            "primed-canvas",
            include_str!("../../../configs/surfaces/primed-canvas.toml"),
        ),
        (
            Kind::Pigment,
            "ultramarine",
            include_str!("../../../configs/pigments/ultramarine.toml"),
        ),
        (
            Kind::Pigment,
            "cadmium-yellow",
            include_str!("../../../configs/pigments/cadmium-yellow.toml"),
        ),
        (
            Kind::Pigment,
            "titanium-white",
            include_str!("../../../configs/pigments/titanium-white.toml"),
        ),
    ] {
        library.add(kind, name, toml).unwrap();
    }
    library
}

/// A 60 by 40 mm painting. Each mark is its path, pigments and load.
fn painting(seed: u64, marks: &[(&str, &str, f64)]) -> Painting {
    let marks: String = marks
        .iter()
        .map(|(path, pigments, load)| {
            format!(
                "<path d=\"{path}\" b:tool=\"round-hog\" b:pigments=\"{pigments}\" \
                 b:load=\"{load}\" b:pressure=\"0 1\" b:start=\"0\"/>"
            )
        })
        .collect();
    parse(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:b=\"urn:bottega:painting:1\" \
         viewBox=\"0 0 0.06 0.04\" b:engine=\"0\" b:support=\"primed-canvas\" b:medium=\"oil\" \
         b:seed=\"{seed}\" b:constraints=\"on\" b:cell=\"0.0002\">{marks}</svg>"
    ))
    .unwrap()
}

fn paint(seed: u64, marks: &[(&str, &str, f64)]) -> Canvas {
    perform(&painting(seed, marks), &library()).unwrap()
}

/// Cell at a position in meters.
fn at(canvas: &Canvas, x: f64, y: f64) -> usize {
    (y / canvas.cell) as usize * canvas.columns + (x / canvas.cell) as usize
}

const ACROSS: &str = "M 0.01 0.02 h 0.04";

#[test]
fn a_stroke_lays_paint_along_its_path_and_nowhere_else() {
    let canvas = paint(1, &[(ACROSS, "ultramarine 1", 1e-7)]);
    for x in [0.012, 0.03, 0.048] {
        assert!(canvas.thickness(at(&canvas, x, 0.02)) > 5e-6);
    }
    assert_eq!(canvas.thickness(at(&canvas, 0.03, 0.005)), 0.0);
    assert_eq!(canvas.thickness(at(&canvas, 0.001, 0.02)), 0.0);
}

#[test]
fn the_brush_gives_up_paint_and_never_makes_any() {
    let load = 1e-7;
    let canvas = paint(1, &[(ACROSS, "ultramarine 1", load)]);
    // 63% of the load goes in one release length, 0.15 m.
    let expected = load * (1.0 - (-0.04_f64 / 0.15).exp());
    let laid = canvas.paint_volume();
    assert!(
        (laid / expected - 1.0).abs() < 0.02,
        "{laid} against {expected}"
    );

    // A second mark adds to the first, though its brush leaves with a little of
    // the wet paint. Paint off the edge is lost.
    let twice = [(ACROSS, "ultramarine 1", load); 2];
    let twice = paint(1, &twice).paint_volume() / expected;
    assert!(twice > 1.9 && twice < 2.0, "{twice}");
    let off_edge = paint(1, &[("M 0.01 0 h 0.04", "ultramarine 1", load)]).paint_volume();
    assert!(off_edge > 0.4 * expected && off_edge < 0.6 * expected);
}

#[test]
fn a_round_brush_narrows_as_the_root_of_pressure_and_a_flat_hardly() {
    let library = library();
    let width = |tool: &str, pressure| {
        let tool = &library.tools[tool];
        track_width(tool, pressure) / track_width(tool, 1.0)
    };
    for (pressure, expected) in [(0.01, 0.1), (0.09, 0.3), (0.25, 0.5)] {
        let round = width("round-hog", pressure);
        assert!((round - expected).abs() < 0.03, "{pressure}: {round}");
        assert!(width("flat-hog", pressure) > 0.7);
    }
}

#[test]
fn a_dab_leaves_a_mark() {
    let canvas = paint(1, &[("M 0.03 0.02 h 0", "ultramarine 1", 1e-7)]);
    assert!(canvas.thickness(at(&canvas, 0.03, 0.02)) > 5e-6);
}

/// Volume that one mark of a 12 mm brush leaves, in cubic meters.
fn laid(tool: &str, path: &str, pressure: Pressure) -> f64 {
    let mut painting = painting(1, &[(path, "ultramarine 1", 1e-7)]);
    painting.marks[0].tool = tool.into();
    painting.marks[0].pressure = pressure;
    perform(&painting, &library()).unwrap().paint_volume()
}

fn firm() -> Pressure {
    Pressure::new(vec![(0.0, 1.0)]).unwrap()
}

#[test]
fn a_dab_that_slips_lays_as_much_as_one_that_does_not() {
    for (tool, contact) in [("round-hog", 0.012), ("flat-hog", 0.003)] {
        let length = |l: f64| laid(tool, &format!("M 0.02 0.02 h {l}"), firm());
        let dab = length(0.0);
        for part in [0.0001, 0.05, 0.5, 0.99] {
            let slipped = length(part * contact);
            let ratio = slipped / dab;
            assert!((ratio - 1.0).abs() < 0.03, "{tool} {part}: {ratio}");
        }
        // Beyond its own contact, a stroke lays more the farther it goes.
        assert!(length(1.5 * contact) > 1.3 * dab, "{tool}");
    }
}

#[test]
fn points_along_a_short_line_change_nothing() {
    let whole = laid("round-hog", "M 0.02 0.02 h 0.003", firm());
    let pieces = laid("round-hog", "M 0.02 0.02 h 0.001 h 0.0005 h 0.0015", firm());
    assert!((pieces / whole - 1.0).abs() < 1e-5, "{}", pieces / whole);
}

#[test]
fn each_touch_of_a_lifted_brush_counts() {
    // Two short touches with the brush lifted between them.
    let lifted = [
        (0.0, 1.0),
        (0.05, 1.0),
        (0.06, 0.0),
        (0.94, 0.0),
        (0.95, 1.0),
    ];
    let twice = laid(
        "flat-hog",
        "M 0.02 0.02 h 0.02",
        Pressure::new(lifted.to_vec()).unwrap(),
    );
    let once = laid("flat-hog", "M 0.02 0.02 h 0", firm());
    assert!((twice / once - 2.0).abs() < 0.1, "{}", twice / once);
}

#[test]
fn a_flat_brush_leaves_square_ends_across_its_path() {
    // Down and to the right, so that the brush is held aslant to the grid.
    let mut painting = painting(1, &[("M 0.02 0.01 l 0.015 0.015", "ultramarine 1", 2e-7)]);
    let covered = |painting: &Painting, along: f64, across: f64| {
        let canvas = perform(painting, &library()).unwrap();
        let [x, y] = [along - across, along + across].map(|v| v * 0.5_f64.sqrt());
        canvas.thickness(at(&canvas, 0.02 + x, 0.01 + y)) > 2e-6
    };
    // A round end bulges past the first point.
    assert!(covered(&painting, -0.004, 0.0));
    painting.marks[0].tool = "flat-hog".to_owned();
    assert!(!covered(&painting, -0.004, 0.0), "the end is not square");
    assert!(covered(&painting, 0.0, 0.0054));
    assert!(covered(&painting, 0.0, -0.0054));
    assert!(
        !covered(&painting, 0.01, 0.0065),
        "it is wider than the brush"
    );
}

#[test]
fn the_lightest_hairline_is_unbroken() {
    let mut painting = painting(1, &[("M 0.005 0.005 L 0.055 0.033", "ultramarine 1", 2e-8)]);
    painting.marks[0].tool = "hairline".to_owned();
    painting.marks[0].pressure = Pressure::new(vec![(0.0, 0.01)]).unwrap();
    let canvas = perform(&painting, &library()).unwrap();
    for x in 30..270 {
        let covered = (0..canvas.rows)
            .filter(|y| canvas.thickness(y * canvas.columns + x) > 2e-6)
            .count();
        assert!((1..=4).contains(&covered), "{covered} cells at column {x}");
    }
}

#[test]
fn a_later_mark_covers_an_earlier_one() {
    let over = paint(
        1,
        &[
            (ACROSS, "ultramarine 1", 3e-7),
            ("M 0.03 0.005 v 0.03", "cadmium-yellow 1", 3e-7),
        ],
    );
    let [r, _, b] = over.color(at(&over, 0.03, 0.02));
    assert!(r > 4.0 * b, "yellow over blue: {r} {b}");
    let [r, _, b] = over.color(at(&over, 0.015, 0.02));
    assert!(b > 2.0 * r, "blue beside it: {r} {b}");
}

#[test]
fn a_new_pigment_leaves_the_films_before_it_alone() {
    let mut marks = vec![
        (ACROSS, "ultramarine 1", 2e-9),
        (ACROSS, "titanium-white 1", 2e-9),
        (ACROSS, "ultramarine 1, titanium-white 1", 2e-9),
        (ACROSS, "titanium-white 1", 2e-9),
    ];
    let before = paint(1, &marks);
    marks.push(("M 0.01 0.035 h 0.04", "cadmium-yellow 1", 2e-9));
    let after = paint(1, &marks);
    for x in [0.015, 0.03, 0.045] {
        let cell = at(&before, x, 0.02);
        assert_eq!(before.color(cell), after.color(cell));
        assert_eq!(before.thickness(cell), after.thickness(cell));
    }
}

#[test]
fn a_thick_coat_hides_the_ridges_beneath_it() {
    // How much the height changes down the crossing, where the first mark's
    // grooves and the weave run across. Grooves are uneven, so over many seeds.
    let unevenness = |marks: &[(&str, &str, f64)]| -> f64 {
        let one = |seed| {
            let mut painting = painting(seed, marks);
            // Once the first has dried, since a brush pushes wet ridges down.
            if let Some(over) = painting.marks.get_mut(1) {
                over.start = 400.0 * 86400.0;
            }
            let canvas = perform(&painting, &library()).unwrap();
            let height = |x: usize, y: usize| {
                let index = y * canvas.columns + x;
                f64::from(canvas.support[index] + canvas.thickness(index))
            };
            (90..110)
                .flat_map(|y| (140..160).map(move |x| (x, y)))
                .map(|(x, y)| (height(x, y + 1) - height(x, y)).abs())
                .sum::<f64>()
        };
        (1..=10).map(one).sum()
    };
    let under = (ACROSS, "ultramarine 1", 4e-7);
    let down = "M 0.03 0.005 v 0.03";
    // What the grooves add to the weave, which shows either way.
    let weave = unevenness(&[]);
    let grooves = unevenness(&[under]) - weave;
    let thin = unevenness(&[under, (down, "cadmium-yellow 1", 2e-8)]) - weave;
    let thick = unevenness(&[under, (down, "cadmium-yellow 1", 1e-6)]) - weave;
    assert!(thin > 0.6 * grooves, "{thin} against {grooves}");
    assert!(thick < 0.25 * grooves, "{thick} against {grooves}");
}

#[test]
fn blue_and_yellow_make_green() {
    let canvas = paint(1, &[(ACROSS, "ultramarine 1, cadmium-yellow 2", 3e-7)]);
    let [r, g, b] = canvas.color(at(&canvas, 0.03, 0.02));
    assert!(g > 1.2 * r && g > 1.2 * b, "{r} {g} {b}");
}

#[test]
fn the_seed_decides_the_surface() {
    let marks = [(ACROSS, "ultramarine 1, titanium-white 1", 1e-7)];
    let heights = |seed| {
        let canvas = paint(seed, &marks);
        let all = 0..canvas.support.len();
        all.map(|i| canvas.support[i] + canvas.thickness(i))
            .collect::<Vec<_>>()
    };
    assert!(heights(1) == heights(1));
    assert!(heights(1) != heights(2));
}

#[test]
fn names_what_is_missing() {
    let error = |painting| perform(&painting, &library()).err().unwrap().to_string();
    let unknown = painting(1, &[(ACROSS, "viridian 1", 1e-7)]);
    assert_eq!(error(unknown), "there is no pigment named viridian");
    let mut vast = painting(1, &[]);
    vast.header.cell = 1e-7;
    assert!(error(vast).contains("use a larger cell"));
}

/// Width of a stroke to the right at its middle, in meters, by how the tool is held: degrees
/// of tilt and the way it leans, and the angle of its edge.
fn width(tool: &str, lean: Option<(f64, f64)>, angle: Option<f64>) -> f64 {
    let mut painting = painting(1, &[(ACROSS, "ultramarine 1", 2e-7)]);
    let mark = &mut painting.marks[0];
    tool.clone_into(&mut mark.tool);
    let way = |degrees| Angle::new(vec![(0.0, degrees)]).unwrap();
    mark.lean = lean.and_then(|(tilt, toward)| Lean::new(vec![(0.0, tilt)], way(toward)));
    mark.angle = angle.map(way);
    let canvas = perform(&painting, &library()).unwrap();
    let painted = (0..canvas.rows)
        .filter(|row| canvas.thickness(row * canvas.columns + canvas.columns / 2) > 5e-6)
        .count();
    painted as f64 * canvas.cell
}

#[test]
fn a_leaning_round_brush_is_broad_sideways_and_narrow_the_way_it_leans() {
    let upright = width("round-hog", None, None);
    assert_eq!(width("round-hog", Some((0.0, 90.0)), None), upright);
    let [ahead, behind] = [0.0, 180.0].map(|way| width("round-hog", Some((70.0, way)), None));
    let aside = width("round-hog", Some((70.0, 90.0)), None);
    assert!(
        ahead < 0.9 * upright && behind < 0.9 * upright,
        "{ahead} {behind} {upright}"
    );
    assert!(aside > 1.2 * upright, "{aside} {upright}");
}

#[test]
fn a_flat_brush_can_be_held_still() {
    let across = width("flat-hog", None, None);
    let [square, slant, edge_on] = [90.0, 45.0, 0.0].map(|a| width("flat-hog", None, Some(a)));
    assert!((square / across - 1.0).abs() < 0.03, "{square} {across}");
    assert!(edge_on < 0.4 * across, "{edge_on} {across}");
    assert!(
        edge_on < slant && slant < across,
        "{edge_on} {slant} {across}"
    );
    // Leaned along its edge it stands on a corner.
    assert!(width("flat-hog", Some((70.0, 90.0)), None) < 0.7 * across);
}

#[test]
fn a_round_brush_has_no_edge_to_turn() {
    let mut turned = painting(1, &[(ACROSS, "ultramarine 1", 1e-7)]);
    turned.marks[0].angle = Angle::new(vec![(0.0, 30.0)]);
    let problem = perform(&turned, &library()).err().unwrap().to_string();
    assert!(problem.contains("no edge"), "{problem}");
}

#[test]
fn configs_refuse_typos_and_bad_values() {
    let mut library = Library::default();
    let mut problem = |toml| {
        library
            .add(Kind::Pigment, "x", toml)
            .unwrap_err()
            .to_string()
    };
    assert!(problem("masstone = \"#112233\"\nscatering = [1, 1, 1]").contains("scatering"));
    assert!(problem("masstone = \"blue\"\nscattering = [1, 1, 1]").contains("not a color"));
    assert!(
        problem("masstone = \"#112233\"\nscattering = [1, -1, 1]\nyield_stress = 1")
            .contains("out of range")
    );
}

/// Strokes side by side, which do not touch, with one brush that is never
/// cleaned unless told.
fn one_brush(marks: &[(&str, f64)]) -> Painting {
    let paths = [
        "M 0.008 0.005 v 0.03",
        "M 0.023 0.005 v 0.03",
        "M 0.038 0.005 v 0.03",
        "M 0.053 0.005 v 0.03",
    ];
    let marks: Vec<_> = paths
        .iter()
        .zip(marks)
        .map(|(path, (p, load))| (*path, *p, *load))
        .collect();
    let mut painting = painting(1, &marks);
    for mark in &mut painting.marks {
        mark.brush = Some(1);
    }
    painting
}

const BLUE: &str = "ultramarine 1";
const WHITE: &str = "titanium-white 1";

/// Color in the middle of each stroke.
fn colors(painting: &Painting) -> Vec<[f32; 3]> {
    let canvas = perform(painting, &library()).unwrap();
    let places = [0.008, 0.023, 0.038, 0.053];
    places[..painting.marks.len()]
        .iter()
        .map(|&x| canvas.color(at(&canvas, x, 0.02)))
        .collect()
}

#[test]
fn a_used_brush_tints_the_next_color_and_the_tint_fades() {
    let load = 1.8e-7;
    let dirty = colors(&one_brush(&[
        (BLUE, load),
        (WHITE, load),
        (WHITE, load),
        (WHITE, load),
    ]));
    let redness: Vec<f32> = dirty.iter().map(|c| c[0]).collect();
    let clean = colors(&one_brush(&[(WHITE, load)]))[0][0];
    assert!(
        redness[1] < 0.7 * clean,
        "not tinted: {redness:?} against {clean}"
    );
    assert!(
        redness.is_sorted() && redness[3] < clean,
        "not fading: {redness:?}"
    );

    // A fiftieth of a full load of 0.18 ml stays, as worked out by hand.
    let by_hand = painting(
        1,
        &[(
            "M 0.023 0.005 v 0.03",
            "ultramarine 1, titanium-white 49",
            load,
        )],
    );
    let canvas = perform(&by_hand, &library()).unwrap();
    let expected = canvas.color(at(&canvas, 0.023, 0.02));
    for (got, expected) in dirty[1].iter().zip(expected) {
        assert!(
            (got - expected).abs() < 0.01,
            "{:?} against {expected}",
            dirty[1]
        );
    }
}

#[test]
fn a_cleaned_brush_is_like_a_new_one() {
    let load = 1.8e-7;
    let mut used = one_brush(&[(BLUE, load), (WHITE, load)]);
    let mut apart = used.clone();
    apart.marks[0].brush = Some(2);
    // Of the second stroke, since the first is made with another brush's hairs.
    let heights = |painting: &Painting| {
        let canvas = perform(painting, &library()).unwrap();
        (0..canvas.support.len())
            .filter(|i| i % canvas.columns > at(&canvas, 0.0155, 0.0))
            .map(|i| (canvas.thickness(i), canvas.color(i)))
            .collect::<Vec<_>>()
    };
    let (fresh, tinted) = (heights(&apart), heights(&used));
    assert!(fresh != tinted);
    // Only the color differs: the brush is loaded as full either way.
    let volume = |cells: &[(f32, [f32; 3])]| cells.iter().map(|c| f64::from(c.0)).sum::<f64>();
    assert!((volume(&fresh) / volume(&tinted) - 1.0).abs() < 1e-4);

    used.cleanings.push(Cleaning {
        after: 1,
        brushes: vec![("round-hog".to_owned(), 1)],
        start: 0.0,
    });
    assert!(heights(&used) == fresh);
    used.cleanings[0].after = 2;
    assert!(heights(&used) == tinted, "it was cleaned too early");
    used.cleanings[0].brushes[0].0 = "mop".to_owned();
    assert!(perform(&used, &library()).is_err());
}

#[test]
fn one_color_on_one_brush_looks_as_if_it_were_cleaned_each_time() {
    let used = one_brush(&[(BLUE, 1e-7), (BLUE, 1.8e-7), ("ultramarine 3", 5e-8)]);
    let mut fresh = used.clone();
    fresh.cleanings = [1, 2]
        .map(|after| Cleaning {
            after,
            brushes: vec![("round-hog".to_owned(), 1)],
            start: 0.0,
        })
        .to_vec();
    for (used, fresh) in colors(&used).iter().zip(colors(&fresh)) {
        for (used, fresh) in used.iter().zip(fresh) {
            assert!((used - fresh).abs() < 1e-5);
        }
    }
}

/// How much more the paint varies from row to row than from column to column in
/// a square 6 mm wide around a place. Lines along x make it large.
fn lines(canvas: &Canvas, x: f64, y: f64) -> f64 {
    let places: Vec<f64> = (-15..15).map(|k| f64::from(k) * canvas.cell).collect();
    let spread = |of: &dyn Fn(f64, f64) -> f64| {
        let means: Vec<f64> = places
            .iter()
            .map(|&a| places.iter().map(|&b| of(a, b)).sum::<f64>() / places.len() as f64)
            .collect();
        let mean = means.iter().sum::<f64>() / means.len() as f64;
        means.iter().map(|m| (m - mean).powi(2)).sum::<f64>()
    };
    let paint = |dx: f64, dy: f64| f64::from(canvas.thickness(at(canvas, x + dx, y + dy)));
    spread(&|row, column| paint(column, row)) / spread(&|column, row| paint(column, row))
}

#[test]
fn a_dab_has_no_lines_and_a_stroke_does() {
    for seed in 1..6 {
        let dab = paint(seed, &[("M 0.03 0.02 h 0", "ultramarine 1", 2e-7)]);
        let stroke = paint(seed, &[(ACROSS, "ultramarine 1", 2e-7)]);
        let (dab, stroke) = (lines(&dab, 0.03, 0.02), lines(&stroke, 0.038, 0.02));
        assert!(dab < 3.0 && stroke > 3.0 * dab, "{seed}: {dab}, {stroke}");
    }
}

#[test]
fn a_stroke_ends_raggedly_and_breaks_up_when_dry() {
    // Where the paint ends, in cells, row by row across the middle of the stroke.
    let canvas = paint(1, &[(ACROSS, "ultramarine 1", 2e-7)]);
    let ends: Vec<usize> = (-12..12)
        .map(|k| {
            let row = at(&canvas, 0.0, 0.02 + f64::from(k) * canvas.cell);
            (0..canvas.columns)
                .rfind(|x| canvas.thickness(row + x) > 1e-6)
                .unwrap()
        })
        .collect();
    let steps = ends.windows(2).filter(|p| p[0].abs_diff(p[1]) >= 2).count();
    assert!(steps >= 4, "{ends:?}");

    let bare = |load: f64| {
        let canvas = paint(1, &[(ACROSS, "ultramarine 1", load)]);
        (0..100)
            .flat_map(|x| (-12..12).map(move |y| (f64::from(x), f64::from(y))))
            .filter(|(x, y)| {
                let index = at(&canvas, 0.02 + x * canvas.cell, 0.02 + y * canvas.cell);
                canvas.thickness(index) < 1e-7
            })
            .count()
    };
    assert_eq!(bare(2e-7), 0);
    assert!(bare(2e-8) > 50, "{}", bare(2e-8));
}

#[test]
fn a_stroke_splits_as_the_brush_lifts_and_not_before() {
    let mut split = 0;
    for seed in 1..21 {
        let mut painting = painting(seed, &[(ACROSS, "ultramarine 1", 2e-7)]);
        painting.marks[0].pressure =
            Pressure::new(vec![(0.0, 1.0), (0.5, 1.0), (1.0, 0.01)]).unwrap();
        let canvas = perform(&painting, &library()).unwrap();
        // Bare cells within the width of the lightest touch.
        let bare = |x: f64| {
            (-8..8)
                .filter(|&k| {
                    canvas.thickness(at(&canvas, x, 0.02 + f64::from(k) * canvas.cell)) < 1e-6
                })
                .count()
        };
        assert_eq!(bare(0.025), 0, "{seed}");
        split += usize::from(bare(0.0495) > 0);
    }
    // About half do. In the others the longest hairs lie side by side.
    assert!(split >= 6, "{split} of 20");
}
