//! What pencils leave on paper, and on paint.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use bottega_engine::{Canvas, Hold, Kind, Lead, Library, PerformError, perform};
use bottega_score::parse;

fn library() -> Library {
    let mut library = Library::default();
    for (kind, name) in [
        (Kind::Tool, "tools"),
        (Kind::Pencil, "pencils"),
        (Kind::Medium, "media"),
        (Kind::Pigment, "pigments"),
        (Kind::Surface, "surfaces"),
    ] {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../configs");
        for entry in fs::read_dir(folder.join(name)).unwrap() {
            let path = entry.unwrap().path();
            let text = fs::read_to_string(&path).unwrap();
            let name = path.file_stem().unwrap().to_str().unwrap();
            library.add(kind, name, &text).unwrap();
        }
    }
    library
}

/// A sheet 40 mm wide and 10 mm high.
fn sheet(marks: &str) -> Result<Canvas, PerformError> {
    sheet_of("drawing-paper", marks, &library())
}

fn sheet_of(paper: &str, marks: &str, library: &Library) -> Result<Canvas, PerformError> {
    let text = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:b=\"urn:bottega:painting:1\" \
         viewBox=\"0 0 0.04 0.01\" b:engine=\"0\" b:support=\"{paper}\" b:medium=\"oil\" \
         b:seed=\"3\" b:constraints=\"on\" b:cell=\"0.0001\">{marks}</svg>"
    );
    perform(&parse(&text).unwrap(), library)
}

fn line(path: &str, pencil: &str, pressure: f64, more: &str) -> String {
    format!(
        "<path d=\"{path}\" b:tool=\"{pencil}\" b:load=\"0\" b:pressure=\"0 {pressure}\" {more} \
         b:start=\"0\"/>"
    )
}

const ALONG: &str = "M 0.002 0.005 H 0.038";
const RULED: &str = "b:ruled=\"on\"";

fn mean(values: impl Iterator<Item = f64>) -> f64 {
    let (sum, count) = values.fold((0.0, 0.0), |(sum, count), v| (sum + v, count + 1.0));
    sum / count
}

/// Cells in some columns and rows, away from the ends of a line.
fn cells(rows: std::ops::Range<usize>) -> impl Iterator<Item = usize> {
    rows.flat_map(|row| (30..370).map(move |column| row * 400 + column))
}

fn depth(after: &Canvas) -> f64 {
    let bare = sheet("").unwrap();
    let down = |at: usize| f64::from(bare.support[at] - after.support[at]);
    mean(cells(48..52).map(down))
}

#[test]
fn a_pass_covers_what_was_measured_for_its_grade_and_force() {
    let library = library();
    for (grade, pressure) in [
        ("2h", 1.0),
        ("hb", 0.5),
        ("hb", 1.0),
        ("4b", 0.5),
        ("6b", 0.5),
    ] {
        let canvas = sheet(&line(ALONG, grade, pressure, RULED)).unwrap();
        let all = mean(cells(0..100).map(|at| f64::from(canvas.covered(at)))) * 0.01;
        let pencil = &library.pencils[grade];
        let wanted = pencil.covers(pressure, &pencil.touches(&Hold::default())) * pencil.point;
        // The cells at the rim of the point and its wear take a little off.
        assert!(
            (0.7..1.15).contains(&(all / wanted)),
            "{grade} at {pressure}: {all:e} for {wanted:e}"
        );
    }
}

#[test]
fn leads_are_as_black_as_their_recipes_measured() {
    let solid = |graphite, clay, carbon_black, wax| {
        let lead = Lead {
            graphite,
            clay,
            carbon_black,
            wax,
            pigments: BTreeMap::new(),
        };
        let none = BTreeMap::new();
        (-lead.color(&none)[1].log10(), lead.mirrors(&none))
    };
    let plain = solid(0.88, 0.07, 0.0, 0.05);
    let matte = [
        solid(15.6, 65.4, 15.0, 21.0),
        solid(19.8, 49.95, 26.25, 21.0),
    ];
    // Strokes of 8B, and of Faber-Castell's matte 8B and 14B.
    for ((black, _), measured) in [(plain, 1.32), (matte[0], 1.46), (matte[1], 1.63)] {
        assert!((black - measured).abs() < 0.02, "{black} for {measured}");
    }
    // They had 19, 7 and 8 units of gloss.
    for ((_, mirrors), measured) in [(matte[0], 7.0 / 19.0), (matte[1], 8.0 / 19.0)] {
        let share = mirrors / plain.1;
        assert!((share - measured).abs() < 0.05, "{share} for {measured}");
    }
    let bad = "hardness = 1e8\npoint = 1e-3\n[lead]\ngraphite = 0\nclay = 1\nwax = 0";
    assert!(library().add(Kind::Pencil, "clay", bad).is_err());
}

#[test]
fn a_lead_hides_the_one_it_is_rubbed_over() {
    let light = |marks: &str| {
        let canvas = sheet(marks).unwrap();
        mean(cells(49..51).map(|at| f64::from(canvas.color(at)[1])))
    };
    let over = |pencil: &str| line(ALONG, pencil, 1.0, RULED).repeat(4);
    let (plain, matte) = (light(&over("6b")), light(&over("matte-8b")));
    let both = light(&(over("6b") + &over("matte-8b")));
    assert!(matte < 0.8 * plain, "{matte} {plain}");
    assert!((both - matte).abs() < 0.15 * (plain - matte), "{both}");
}

#[test]
fn softer_leads_are_darker_and_harder_ones_dig_deeper() {
    let drawn =
        ["2h", "hb", "2b", "4b", "6b"].map(|grade| sheet(&line(ALONG, grade, 1.0, RULED)).unwrap());
    let light = drawn
        .each_ref()
        .map(|canvas| mean(cells(48..52).map(|at| f64::from(canvas.color(at)[1]))));
    assert!(
        light[1] > light[2] && light[2] > light[3] && light[3] > light[4],
        "{light:?}"
    );
    let depths = drawn.each_ref().map(depth);
    assert!(depths.is_sorted_by(|a, b| a > b), "{depths:?}");
    // Ballpoints leave 21 to 32 micrometers.
    assert!((1.0e-5..3.5e-5).contains(&depths[0]), "{depths:?}");
    let faint = depth(&sheet(&line(ALONG, "2h", 0.1, RULED)).unwrap());
    assert!(faint < 0.1 * depths[0], "{faint}");
}

#[test]
fn graphite_lands_on_the_tops_of_the_tooth_and_skips_a_groove() {
    let shade: String = (0..30)
        .map(|index| {
            let y = 0.0015 + 0.00024 * f64::from(index);
            line(&format!("M 0.002 {y} H 0.038"), "2b", 0.2, RULED)
        })
        .collect();
    let (bare, plain) = (sheet("").unwrap(), sheet(&shade).unwrap());
    let level = mean(cells(30..70).map(|at| f64::from(bare.support[at])));
    let on = |high: bool| {
        let side = cells(30..70).filter(|&at| (f64::from(bare.support[at]) > level) == high);
        mean(side.map(|at| f64::from(plain.covered(at))))
    };
    // Not by more, since paper springs and the point reaches some way down.
    assert!(on(true) > 1.5 * on(false), "{} {}", on(true), on(false));

    let covered = |canvas: &Canvas| mean(cells(49..51).map(|at| f64::from(canvas.covered(at))));
    let heavy = line(ALONG, "2h", 1.0, RULED);
    let gained =
        covered(&sheet(&(heavy.clone() + &shade)).unwrap()) - covered(&sheet(&heavy).unwrap());
    assert!(
        gained < 0.5 * covered(&plain),
        "{gained} {}",
        covered(&plain)
    );
}

#[test]
fn a_free_hand_wanders_and_a_ruler_does_not() {
    // The middle of the line in each column.
    let middles = |more: &str| {
        let canvas = sheet(&line(ALONG, "6b", 1.0, more)).unwrap();
        let middles: Vec<f64> = (30..370)
            .map(|column| {
                let on = |row: usize| f64::from(canvas.covered(row * 400 + column));
                let sum: f64 = (0..100).map(on).sum();
                (0..100).map(|row| row as f64 * on(row)).sum::<f64>() / sum
            })
            .collect();
        // Over a millimeter at a time, which leaves out the crumbling of the point.
        let spans: Vec<f64> = middles
            .chunks(10)
            .map(|s| mean(s.iter().copied()))
            .collect();
        let whole = mean(spans.iter().copied());
        mean(spans.iter().map(|s| (s - whole).powi(2))).sqrt()
    };
    let (free, ruled) = (middles(""), middles(RULED));
    // In cells of a tenth of a millimeter.
    assert!(free > 1.5 * ruled && free < 4.0, "{free} {ruled}");
}

#[test]
fn a_ruled_line_does_not_follow_the_bumps_of_the_paper() {
    for (pencil, pressure) in [("hb", 0.4), ("hb", 0.9), ("2b", 0.4), ("4b", 0.9)] {
        let canvas = sheet(&line(ALONG, pencil, pressure, RULED)).unwrap();
        let strays = (30..370)
            .collect::<Vec<usize>>()
            .chunks(3)
            .map(|columns| {
                let on = |row: usize| -> f64 {
                    let cells = columns.iter().map(|column| row * 400 + column);
                    cells.map(|at| f64::from(canvas.covered(at))).sum()
                };
                let sum: f64 = (0..100).map(on).sum();
                let middle = (0..100)
                    .map(|row| (row as f64 + 0.5) * on(row))
                    .sum::<f64>()
                    / sum;
                (middle - 50.0).powi(2)
            })
            .collect::<Vec<_>>();
        // In cells of a tenth of a millimeter.
        let strays = mean(strays.into_iter()).sqrt();
        assert!(strays < 0.45, "{pencil} at {pressure}: {strays}");
    }
}

#[test]
fn a_drawing_lies_beneath_paint_and_holds_only_to_dry_paint() {
    let stroke = |pigments: &str, load: &str| {
        format!(
            "<path d=\"M 0.005 0.005 H 0.035\" b:tool=\"round-hog\" b:pigments=\"{pigments}\" \
             b:load=\"{load}\" b:pressure=\"0 0.8\" b:start=\"0\"/>"
        )
    };
    // Close to the start, where there is paint for sure.
    let near = || (48..52).flat_map(|row| (80..160).map(move |column| row * 400 + column));
    let light = |canvas: &Canvas| mean(near().map(|at| f64::from(canvas.color(at)[1])));
    let drawing = line(ALONG, "6b", 1.0, RULED);
    for (pigments, load, shows) in [
        ("titanium-white 1", "3e-7", false),
        ("yellow-ochre 1, linseed-oil 30", "5e-8", true),
    ] {
        let paint = stroke(pigments, load);
        let without = light(&sheet(&paint).unwrap());
        let with = light(&sheet(&(drawing.clone() + &paint)).unwrap());
        assert_eq!(without - with > 0.1, shows, "{pigments}: {without} {with}");
    }

    let paint = stroke("titanium-white 1", "3e-7");
    let held = |start: &str| {
        let late = drawing.replace("b:start=\"0\"", &format!("b:start=\"{start}\""));
        let canvas = sheet(&(paint.clone() + &late)).unwrap();
        let thick = mean(near().map(|at| f64::from(canvas.thickness(at))));
        (mean(near().map(|at| f64::from(canvas.covered(at)))), thick)
    };
    let ((wet, before), (dry, after)) = (held("0"), held("9000000"));
    assert!(wet < 0.01 && dry > 0.2, "{wet} {dry}");
    assert!(
        (before - after).abs() < 1.0e-3 * before,
        "the paint changed"
    );
}

#[test]
fn a_pencil_takes_no_paint() {
    let wrong = line(ALONG, "hb", 1.0, "b:pigments=\"ultramarine 1\"")
        .replace("b:load=\"0\"", "b:load=\"1e-7\"");
    assert!(matches!(sheet(&wrong), Err(PerformError::Loaded(name)) if name == "hb"));
}

#[test]
fn the_side_of_a_lead_lays_much_more_of_it_and_hardly_dents_the_paper() {
    let library = library();
    let pencil = &library.pencils["4b"];
    let held = |tilt: f64, toward: f64| Hold {
        tilt: tilt.to_radians(),
        toward: toward.to_radians(),
        turned: 0.0,
    };
    let widths = [0.0, 30.0, 60.0, 70.0].map(|tilt| pencil.touches(&held(tilt, 90.0)).across);
    assert!(widths.is_sorted_by(|a, b| a < b), "{widths:?}");
    assert_eq!(widths[0], 0.5 * pencil.point);
    // Lying down, all of the side touches, and no more.
    let lying = pencil.touches(&held(80.0, 90.0));
    assert!((2.0 * lying.across - pencil.side()).abs() < 1e-9);

    let drawn = |more: &str| sheet(&line(ALONG, "4b", 1.0, &format!("{RULED} {more}"))).unwrap();
    let covered = |canvas: &Canvas, rows| mean(cells(rows).map(|at| f64::from(canvas.covered(at))));
    let upright = drawn("");
    // Across the way it goes, and along it.
    let broad = drawn("b:tilt=\"0 75\" b:lean=\"0 90\"");
    let thin = drawn("b:tilt=\"0 75\" b:lean=\"0 0\"");
    let all = covered(&broad, 0..100) / covered(&upright, 0..100);
    assert!((5.0..10.0).contains(&all), "{all}");
    // The hand is lighter, so no spot gets more than from the point.
    let (dark, side) = (covered(&upright, 49..51), covered(&broad, 40..60));
    assert!((0.5..1.0).contains(&(side / dark)), "{side} {dark}");
    assert!(depth(&broad) < 0.3 * depth(&upright));
    assert!(covered(&thin, 30..40) < 0.01);

    let refused = sheet(&line(ALONG, "hb", 0.5, "b:angle=\"0 90\""))
        .err()
        .unwrap();
    assert!(refused.to_string().contains("no edge"));
}

#[test]
fn crayons_have_the_colors_of_their_pigments() {
    let library = library();
    let color = |name: &str| library.pencils[name].lead.color(&library.pigments);
    let [black, white, sanguine, bistre] =
        ["black", "white", "sanguine", "bistre"].map(|name| color(&format!("conte-{name}")));
    assert!(black[1] < 0.05 && white[1] > 0.75, "{black:?} {white:?}");
    for [r, g, b] in [sanguine, bistre] {
        assert!(r > g && g > b, "{r} {g} {b}");
    }
    assert!(sanguine[0] > 2.0 * sanguine[1] && sanguine[0] > 1.5 * bistre[0]);

    // A pigment that is not there, and a stick that is both or neither.
    let mut library = library;
    library.pigments.remove("burnt-sienna");
    let refused = sheet_of(
        "laid-paper",
        &line(ALONG, "conte-sanguine", 0.5, ""),
        &library,
    );
    let said = refused.err().unwrap().to_string();
    assert!(said.contains("burnt-sienna"), "{said}");
    for ends in ["", "core = 2e-3\nedge = 2e-2"] {
        let odd = format!(
            "hardness = 1e7\npoint = 1e-3\n{ends}\n[lead]\nclay = 1\nwax = 1\ngraphite = 1"
        );
        assert!(library.add(Kind::Pencil, "odd", &odd).is_err(), "{ends}");
    }
}

#[test]
fn a_crayon_lies_down_on_its_long_edge() {
    let library = library();
    let crayon = &library.pencils["conte-black"];
    let broad = |tilt: f64| {
        let hold = Hold {
            tilt: tilt.to_radians(),
            toward: 90_f64.to_radians(),
            turned: 0.0,
        };
        2.0 * crayon.touches(&hold).across
    };
    let widths = [0.0, 60.0, 70.0, 80.0].map(broad);
    assert!(widths.is_sorted_by(|a, b| a < b), "{widths:?}");
    assert!((widths[0] - crayon.point).abs() < 1e-9);
    assert!((widths[3] - crayon.edge).abs() < 1e-9, "{widths:?}");
}

#[test]
fn a_light_crayon_catches_on_the_ribs_of_laid_paper() {
    let library = library();
    let drawn = |paper: &str, pressure: f64| {
        let side = format!("{RULED} b:tilt=\"0 80\" b:lean=\"0 90\"");
        sheet_of(
            paper,
            &line(ALONG, "conte-black", pressure, &side),
            &library,
        )
        .unwrap()
    };
    // How much more the rows of a stroke differ than the columns do.
    let striped = |canvas: &Canvas| {
        let covered = |row: usize, column: usize| f64::from(canvas.covered(row * 400 + column));
        let spread = |values: Vec<f64>| {
            let middle = mean(values.iter().copied());
            mean(values.iter().map(|v| (v - middle).powi(2))).sqrt()
        };
        let rows = (35..65).map(|row| mean((60..100).map(|column| covered(row, column))));
        let columns = (60..100).map(|column| mean((35..65).map(|row| covered(row, column))));
        spread(rows.collect()) / spread(columns.collect())
    };
    let (laid, plain) = (
        striped(&drawn("laid-paper", 0.22)),
        striped(&drawn("drawing-paper", 0.22)),
    );
    assert!(laid > 1.5 * plain, "{laid} {plain}");
    let middle = |canvas: &Canvas| mean(cells(40..60).map(|at| f64::from(canvas.covered(at))));
    let (light, firm) = (
        middle(&drawn("laid-paper", 0.2)),
        middle(&drawn("laid-paper", 1.0)),
    );
    assert!(light < 0.6 && firm > light + 0.2, "{light} {firm}");
}

#[test]
fn a_band_of_crayon_is_as_dark_at_its_sides_as_in_the_middle() {
    let library = library();
    // The stick goes down the sheet and lies across it.
    let down = "M 0.02 0.001 V 0.009";
    let side = format!("{RULED} b:tilt=\"0 80\" b:lean=\"0 0\"");
    let mark = line(down, "conte-black", 0.6, &side);
    let canvas = sheet_of("drawing-paper", &mark, &library).unwrap();
    let covered = |columns: std::ops::Range<usize>| {
        let cells = (30..70).flat_map(|row| columns.clone().map(move |c| row * 400 + c));
        mean(cells.map(|at| f64::from(canvas.covered(at))))
    };
    // The edge ends at 75, and its corner is round for 0.75 mm.
    let (middle, rim, outside) = (covered(150..250), covered(90..100), covered(60..70));
    assert!(rim > 0.8 * middle && middle > 0.2, "{rim} {middle}");
    assert!(outside < 0.01, "{outside}");
}
