//! A small field, with no oil, lights or graphics adapter required.

use bottega_engine::{Kind, Library, Particles, Picture};
use bottega_score::{Cleaning, Painting, Pressure, parse};

fn library() -> Library {
    let mut library = Library::default();
    macro_rules! add {
        ($kind:ident, $folder:literal, $name:literal) => {
            library
                .add(
                    Kind::$kind,
                    $name,
                    include_str!(concat!("../../../configs/", $folder, "/", $name, ".toml")),
                )
                .unwrap()
        };
    }
    add!(Medium, "media", "plasma");
    add!(Surface, "surfaces", "primed-canvas");
    add!(Tool, "tools", "round-hog");
    add!(Tool, "tools", "soft-blender");
    add!(Pigment, "pigments", "ultramarine");
    add!(Pigment, "pigments", "linseed-oil");
    add!(Pigment, "pigments", "cadmium-red");
    library
}

fn score(path: &str) -> Painting {
    parse(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:b="urn:bottega:painting:1"
          viewBox="0 0 .09 .06" b:cell=".0004" b:engine="0" b:constraints="on"
          b:medium="plasma" b:support="primed-canvas" b:seed="31">
          <path d="{path}" b:tool="round-hog" b:pressure="0 .75, 1 .4"
            b:pigments="ultramarine 1" b:load="2e-7" b:start="0"/>
        </svg>"#
    ))
    .unwrap()
}

fn render(score: &Painting) -> Picture {
    Particles::perform(score, &library()).unwrap().frame(0.0)
}

const CURVE: &str = "M .01 .03 Q .023 .015 .04 .03 T .078 .03";

#[test]
fn linseed_oil_dilutes_light_without_emitting_any() {
    let mut painting = score(CURVE);
    let plain = render(&painting);
    painting.marks[0].pigments.push(("linseed-oil".into(), 4.0));
    let diluted = render(&painting);
    let sum = |p: &Picture| p.rgba.iter().map(|&v| u64::from(v)).sum::<u64>();
    painting.marks[0].pigments.remove(0);
    let oil = render(&painting);
    assert!(sum(&plain) > sum(&diluted) && sum(&diluted) > sum(&oil));
    painting.marks.clear();
    assert!(oil == render(&painting));
}

#[test]
fn frames_can_be_taken_in_any_order_and_the_loop_closes() {
    let mut painting = score(CURVE);
    let particles = Particles::perform(&painting, &library()).unwrap();
    let first = particles.frame(0.0);
    assert_eq!((first.width, first.height), (225, 150));
    assert!(first != particles.frame(0.5));
    assert!(first == particles.frame(1.0));
    assert!(first == render(&painting));
    painting.marks[0].start = 60.0;
    assert!(first != render(&painting));
    painting.marks[0].start = 0.0;
    painting.header.seed += 1;
    assert!(first != render(&painting));
}

#[test]
fn worker_count_does_not_change_a_frame() {
    let score = score(CURVE);
    let with = |workers| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(workers)
            .build()
            .unwrap()
            .install(|| render(&score))
    };
    assert!(with(1) == with(3));
}

#[test]
fn a_medium_can_assign_its_own_light_or_use_the_pigment_color() {
    let mut library = library();
    let mut painting = score(CURVE);
    let config = r##"
        default_surface = "primed-canvas"
        background = "#000000"
        travel = 0.05
        turbulence = 0.25
        exposure = 1.0
        [emission]
        cadmium-red = "#00ff00"
    "##;
    library.add(Kind::Medium, "aurora", config).unwrap();
    painting.header.medium = "aurora".into();
    let model = &library.media["aurora"].model;
    let mark = &mut painting.marks[0];
    assert_eq!(
        model.preview_color(&mark.pigments, &library),
        library.pigments["ultramarine"].masstone.srgb
    );
    mark.pigments[0].0 = "cadmium-red".into();
    assert_eq!(model.preview_color(&mark.pigments, &library), [0, 255, 0]);
    let picture = Particles::perform(&painting, &library).unwrap().frame(0.0);
    assert!(picture.rgba.as_chunks::<4>().0.iter().any(|p| p[1] > p[0]));
    for (field, invalid) in [
        ("travel = 0.05", "travel = 0"),
        ("turbulence = 0.25", "turbulence = 1.1"),
        ("exposure = 1.0", "exposure = inf"),
        ("travel", "unknown"),
    ] {
        assert!(
            library
                .add(Kind::Medium, "invalid", &config.replace(field, invalid))
                .is_err()
        );
    }
}

#[test]
fn a_lifted_brush_keeps_its_charge_without_dimming_other_streams() {
    let mut painting = score(CURVE);
    let alone = render(&painting);
    let mut lifted = score("M .02 .04 H 1.9").marks.remove(0);
    lifted.pressure = Pressure::new(vec![(0.0, 0.0), (1.0, 0.0)]).unwrap();
    lifted.brush = Some(1);
    painting.marks.push(lifted);
    assert!(alone == render(&painting));

    let mut next = score("M .067 .013 h 0").marks.remove(0);
    next.brush = Some(1);
    next.pigments.clear();
    next.load = 0.0;
    painting.marks.push(next);
    let charged = render(&painting);
    painting.marks[2].brush = Some(2);
    assert!(charged != render(&painting));
}

#[test]
fn a_dab_lights_the_field_and_a_lifted_brush_does_not() {
    let mut painting = score("M .045 .03 h 0");
    let blue = render(&painting);
    painting.marks[0].pigments = vec![("cadmium-red".into(), 1.0)];
    let red = render(&painting);
    let strong = |picture: &Picture, channel| {
        picture
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[channel] > 160)
            .count()
    };
    assert!(strong(&blue, 2) > strong(&blue, 0));
    assert!(strong(&red, 0) > strong(&red, 2));
    painting.marks[0].pressure = Pressure::new(vec![(0.0, 0.0)]).unwrap();
    let dark = render(&painting);
    painting.marks.clear();
    assert!(dark == render(&painting));
    assert!(
        dark.rgba
            .as_chunks::<4>()
            .0
            .iter()
            .all(|p| *p == [2, 4, 16, 255])
    );
}

#[test]
fn an_empty_brush_bends_another_stream_but_makes_no_light() {
    let mut painting = score(CURVE);
    let alone = render(&painting);
    let mut comb = score("M .045 .01 V .055").marks.remove(0);
    comb.tool = "soft-blender".into();
    comb.pigments.clear();
    comb.load = 0.0;
    painting.marks.push(comb);
    assert!(alone != render(&painting));
    painting.marks.remove(0);
    let empty = render(&painting);
    painting.marks.clear();
    assert!(empty == render(&painting));
}

#[test]
fn a_numbered_brush_keeps_its_charge_until_cleaned() {
    let mut painting = score("M .02 .02 h .01");
    painting.marks[0].brush = Some(1);
    let mut again = score("M .06 .04 h .015").marks.remove(0);
    again.brush = Some(1);
    again.pigments.clear();
    again.load = 0.0;
    painting.marks.push(again);
    let charged = render(&painting);
    painting.cleanings.push(Cleaning {
        after: 1,
        start: 0.0,
        brushes: vec![("round-hog".into(), 1)],
    });
    let cleaned = render(&painting);
    assert!(charged != cleaned);
    painting.cleanings.clear();
    painting.marks[1].brush = Some(2);
    assert!(cleaned == render(&painting));
}

#[test]
fn bad_names_and_unreasonable_grids_fail_before_tracing() {
    let problem = |score| {
        Particles::perform(&score, &library())
            .err()
            .unwrap()
            .to_string()
    };
    let mut painting = score(CURVE);
    painting.marks[0].tool = "mist".into();
    assert!(problem(painting).contains("no tool named mist"));
    let mut painting = score(CURVE);
    painting.marks[0].pigments[0].0 = "pear".into();
    assert!(problem(painting).contains("no pigment named pear"));
    let mut painting = score(CURVE);
    painting.cleanings.push(Cleaning {
        after: 1,
        start: 0.0,
        brushes: vec![("mist".into(), 1)],
    });
    assert!(problem(painting).contains("no tool named mist"));
    let mut painting = score(CURVE);
    painting.header.cell = 1e-10;
    assert!(problem(painting).contains("use a larger cell"));
}
