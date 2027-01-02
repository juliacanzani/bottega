//! Numerical and score-level behavior of the diffraction medium.

use bottega_engine::{Animation, Area, Kind, Library, Model, Picture, Waves};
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
    add!(Medium, "media", "diffraction");
    add!(Surface, "surfaces", "primed-canvas");
    add!(Tool, "tools", "round-hog");
    add!(Tool, "tools", "soft-blender");
    add!(Pigment, "pigments", "titanium-white");
    add!(Pigment, "pigments", "ultramarine");
    add!(Pigment, "pigments", "linseed-oil");
    let Model::Diffraction(config) = &mut library.media.get_mut("diffraction").unwrap().model
    else {
        unreachable!()
    };
    // Bound the spread tightly enough to see an unlit border.
    config.reach = 0.027;
    library
}

fn score(d: &str) -> Painting {
    parse(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:b="urn:bottega:painting:1"
        viewBox="0 0 .09 .06" b:cell=".0004" b:engine="0" b:constraints="on"
        b:medium="diffraction" b:support="primed-canvas" b:seed="81">
        <path d="{d}" b:tool="round-hog" b:pressure="0 .72" b:pigments="titanium-white 1"
          b:load="1.5e-7" b:start="0"/>
        </svg>"#
    ))
    .unwrap()
}

fn render(painting: &Painting) -> Picture {
    Waves::perform(painting, &library()).unwrap().frame(0.0)
}

fn light(p: &Picture) -> u64 {
    p.rgba
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|pixel| &pixel[..3])
        .map(|v| u64::from(*v))
        .sum()
}

const DOT: &str = "M .045 .03 h 0";
const LINE: &str = "M .01 .03 H .08";

#[test]
fn equal_slits_add_in_phase_and_cancel_half_a_turn_apart() {
    for path in [DOT, LINE] {
        let mut painting = score(path);
        let single = render(&painting);
        painting.marks.push(painting.marks[0].clone());
        assert!(light(&render(&painting)) > light(&single));
        painting.marks[1].start = 120.0;
        let dark = render(&painting);
        painting.marks[1].start = 240.0;
        assert!(light(&render(&painting)) > light(&single));
        painting.marks.clear();
        assert!(dark == render(&painting));
    }
}

#[test]
fn the_field_loops_without_drift_and_tracks_the_score() {
    let mut painting = score(LINE);
    let waves = Waves::perform(&painting, &library()).unwrap();
    let first = waves.frame(0.0);
    assert_eq!((first.width, first.height), (225, 150));
    assert!(first != waves.frame(0.25));
    assert!(first == waves.frame(1.0));
    assert!(first == waves.frame(0.0));
    painting.header.seed += 1;
    assert!(first != render(&painting));
    painting.header.seed -= 1;
    painting.marks[0].pressure = Pressure::new(vec![(0.0, 0.1), (1.0, 1.0)]).unwrap();
    assert!(first != render(&painting));
    painting.marks[0].pressure = Pressure::new(vec![(0.0, 0.0)]).unwrap();
    let lifted = render(&painting);
    painting.marks.clear();
    assert!(lifted == render(&painting));
}

#[test]
fn waves_can_enter_from_outside_but_never_wrap_to_the_far_edge() {
    let mut painting = score("M -.003 .03 h 0");
    let picture = render(&painting);
    painting.marks.clear();
    let blank = render(&painting);
    assert!(light(&picture) > light(&blank));
    let stride = picture.width as usize * 4;
    for (row, dark) in picture
        .rgba
        .chunks_exact(stride)
        .zip(blank.rgba.chunks_exact(stride))
    {
        assert_eq!(&row[110 * 4..], &dark[110 * 4..]);
    }
}

#[test]
fn a_clean_sweep_delays_an_earlier_source_but_emits_no_light() {
    let mut painting = score(LINE);
    let plain = render(&painting);
    let mut sweep = score("M .045 .01 V .05").marks.remove(0);
    sweep.tool = "soft-blender".into();
    sweep.pigments.clear();
    sweep.load = 0.0;
    painting.marks.push(sweep);
    assert!(plain != render(&painting));
    painting.marks.swap(0, 1);
    assert!(plain == render(&painting));
    painting.marks.pop();
    let swept = render(&painting);
    painting.marks.clear();
    assert!(swept == render(&painting));
}

#[test]
fn a_numbered_brush_can_light_a_second_pinhole_until_cleaned() {
    let mut painting = score("M .015 .03 h 0");
    painting.marks[0].brush = Some(1);
    let mut again = score("M .075 .03 h 0").marks.remove(0);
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
    let washed = render(&painting);
    assert!(light(&charged) > light(&washed));
    painting.marks.pop();
    assert!(washed == render(&painting));
}

#[test]
fn wavelength_changes_the_fringe_spacing_and_bad_optics_are_rejected() {
    let painting = score(DOT);
    let mut library = library();
    let original = render(&painting);
    let Model::Diffraction(config) = &mut library.media.get_mut("diffraction").unwrap().model
    else {
        unreachable!()
    };
    config.wavelengths[0] *= 2.0;
    let changed = Waves::perform(&painting, &library).unwrap().frame(0.0);
    assert!(original != changed);
    let text = include_str!("../../../configs/media/diffraction.toml");
    for field in ["distance", "reach", "exposure", "wavelengths"] {
        let invalid = text
            .lines()
            .map(|line| {
                if !line.starts_with(field) {
                    return line.to_owned();
                }
                if field == "wavelengths" {
                    "wavelengths = [0.01, 0.0, 0.02]".into()
                } else {
                    format!("{field} = -1.0")
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let error = library.add(Kind::Medium, "bad", &invalid).unwrap_err();
        assert!(error.to_string().contains(field));
    }
}

#[test]
fn a_detail_includes_light_from_the_rest_of_the_score_on_any_thread_count() {
    let painting = score("M .026 .009 Q .077 .027 .025 .051");
    let library = library();
    let region = Area {
        left: 110,
        top: 67,
        width: 113,
        height: 83,
    };
    let view = |threads, crop_first| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap()
            .install(|| {
                let field = Animation::perform(&painting, &library).unwrap();
                if crop_first {
                    field.view(0.413, Some(region), Some(81))
                } else {
                    field.frame(0.413).crop(region).fit(81)
                }
            })
    };
    let detail = view(1, false);
    assert!(detail == view(3, true));
    assert!(
        (detail.rgba.as_chunks::<4>().0)
            .iter()
            .any(|pixel| pixel[2] > 100)
    );
}

#[test]
fn clear_oil_contributes_no_light_and_dilutes_a_mixture() {
    let mut painting = score(DOT);
    painting.marks[0].pigments = vec![("ultramarine".into(), 1.0)];
    let full = light(&render(&painting));
    painting.marks[0].pigments.push(("linseed-oil".into(), 3.0));
    let diluted = light(&render(&painting));
    painting.marks[0].pigments.remove(0);
    let clear = render(&painting);
    assert!(full > diluted && diluted > light(&clear));
    painting.marks.clear();
    assert!(clear == render(&painting));
}
