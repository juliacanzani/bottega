use super::*;
use crate::{Kind, Model, perform::left_on_tool};
use bottega_score::{Painting, parse};
use std::sync::OnceLock;

fn library() -> &'static Library {
    static LIBRARY: OnceLock<Library> = OnceLock::new();
    LIBRARY.get_or_init(|| {
        let mut lib = Library::default();
        macro_rules! add {
            ($kind:ident, $dir:literal, $name:literal) => {
                lib.add(
                    Kind::$kind,
                    $name,
                    include_str!(concat!("../../../../configs/", $dir, "/", $name, ".toml")),
                )
                .unwrap()
            };
        }
        add!(Medium, "media", "marbling");
        add!(Surface, "surfaces", "primed-canvas");
        add!(Tool, "tools", "round-hog");
        add!(Tool, "tools", "flat-hog");
        add!(Tool, "tools", "large-soft-blender");
        add!(Pigment, "pigments", "ultramarine");
        add!(Pigment, "pigments", "cadmium-red");
        add!(Pigment, "pigments", "linseed-oil");
        add!(Light, "lights", "standard");
        lib
    })
}

fn bath() -> &'static Marbling {
    let Model::Marbling(bath) = &library().media["marbling"].model else {
        panic!()
    };
    bath
}

fn score(paths: &str) -> Painting {
    parse(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:b="urn:bottega:painting:1"
        viewBox="0 0 .12 .08" b:cell=".00025" b:engine="0" b:constraints="on"
        b:medium="marbling" b:support="primed-canvas" b:seed="81">{paths}</svg>"#
    ))
    .unwrap()
}

fn sweep(tool: &str, path: &str) -> String {
    format!(r#"<path d="{path}" b:tool="{tool}" b:pressure="0 .05" b:load="0" b:start="0"/>"#)
}

const DROP: &str = r#"<path d="M.06 .04 h0" b:tool="round-hog" b:pigments="ultramarine 1"
                       b:pressure="0 1" b:load="1.2e-7" b:start="0"/>"#;

fn prepare(painting: &Painting) -> Vec<Pass> {
    let mut state = Bath::new(&painting.header, library()).unwrap();
    for mark in &painting.marks {
        state.add(mark).unwrap();
    }
    state.passes
}

fn determinant(at: Vec2, map: impl Fn(Vec2) -> Vec2) -> f64 {
    let h = 1e-8;
    let derivative = |d| (map(at + d) - map(at - d)) / (2.0 * h);
    let dx = derivative(Vec2::new(h, 0.0));
    let dy = derivative(Vec2::new(0.0, h));
    dx.x * dy.y - dx.y * dy.x
}

#[test]
fn a_spreading_drop_preserves_the_area_of_every_older_ring() {
    let drop = Drop {
        center: Vec2::new(0.03, 0.05),
        radius_sq: 0.007f64.powi(2),
    };
    assert!(drop.before(drop.center).is_none());
    let old_radius_sq = |r| {
        let q = drop
            .before(drop.center + Vec2::new(0.6 * r, -0.8 * r))
            .unwrap()
            - drop.center;
        q.dot(q)
    };
    for (inner, outer) in [(0.00701, 0.008), (0.012, 0.027), (0.05, 0.35)] {
        let old_area = PI * (old_radius_sq(outer) - old_radius_sq(inner));
        let new_area = PI * (outer * outer - inner * inner);
        assert!((old_area / new_area - 1.0).abs() < 1e-12);
    }
}

#[test]
fn drops_account_for_the_actual_volume_lost_from_the_brush() {
    for path in ["M.06 .04 h0", "M.01 .04 C.01 .08 .1 0 .11 .04"] {
        let painting = score(&DROP.replace("M.06 .04 h0", path));
        let mark = &painting.marks[0];
        let remaining = left_on_tool(mark, &library().tools["round-hog"], painting.header.cell);
        let passes = prepare(&painting);
        let Pass::Scatter(drops, _) = &passes[0] else {
            panic!()
        };
        let applied = drops
            .iter()
            .map(|d| d.radius_sq * PI * bath().film)
            .sum::<f64>();
        assert!((applied / mark.load - (1.0 - remaining)).abs() < 1e-12);
    }
}

#[test]
fn straight_and_waved_combs_conserve_area_and_reverse() {
    for (forward, reverse) in [
        ("M0 .04H.12", "M.12 .04H0"),
        (
            "M0 .04C.04 .03 .08 .05 .12 .04",
            "M.12 .04C.08 .05 .04 .03 0 .04",
        ),
    ] {
        for tool in ["flat-hog", "large-soft-blender"] {
            let passes = prepare(&score(&(sweep(tool, forward) + &sweep(tool, reverse))));
            let [Pass::Rake(a), Pass::Rake(b)] = &passes[..] else {
                panic!()
            };
            let mut worst = 0.0_f64;
            for i in 0..120 {
                for j in 0..80 {
                    let p = Vec2::new((i as f64 + 0.5) * 0.001, (j as f64 + 0.5) * 0.001);
                    worst = worst.max((b.before(a.before(p)) - p).hypot());
                }
            }
            // Reversed Beziers can flatten to slightly different vertices.
            eprintln!("{tool} {forward} reverse error {worst:e} m");
            assert!(worst < 1e-10, "reverse error {worst} m");
            let p = Vec2::new(0.057, 0.0413);
            assert!((a.before(p) - p).hypot() > 0.0001);
            assert!((determinant(p, |q| a.before(q)) - 1.0).abs() < 1e-7);
        }
    }
}

#[test]
fn comb_pitch_is_physical_and_a_short_pass_only_has_one_tip() {
    let passes = prepare(&score(
        &(sweep("flat-hog", "M0 .04 H.12") + &sweep("flat-hog", "M.01 .04 H.11")),
    ));
    let [Pass::Rake(comb), Pass::Draw(_)] = &passes[..] else {
        panic!()
    };
    let dx = |y| 0.065 - comb.before(Vec2::new(0.065, y)).x;
    assert!((dx(0.04) - dx(0.04508)).abs() < 1e-12);
    assert!(dx(0.04) > 2.0 * dx(0.04254));
}

#[test]
fn last_drop_occupies_the_center_and_an_empty_tool_adds_no_ink() {
    let blue = DROP.to_owned();
    let red = DROP.replace("ultramarine", "cadmium-red");
    let center = Vec2::new(0.06, 0.04);
    let sample = |paths: &str| bath().trace(&prepare(&score(paths)), center);
    let a = sample(&(blue.clone() + &red));
    let b = sample(&(red + &blue));
    assert!(a[0] > a[2] && b[2] > b[0]);
    assert_eq!(
        sample(&sweep("round-hog", "M0 .01L.12 .07")),
        bath().paper.linear
    );
    assert_eq!(sample(&DROP.replace("0 1", "0 0")), bath().paper.linear);
}

#[test]
fn the_pigment_profile_conserves_mass_and_travels_with_the_drop() {
    let ink = DROP.replace("ultramarine 1", "ultramarine 3, linseed-oil 1");
    let passes = prepare(&score(&(ink + &sweep("flat-hog", "M0 .04 H.12"))));
    let Pass::Scatter(_, deposit) = &passes[0] else {
        panic!()
    };
    let sample = |t| deposit.print(bath().paper.linear, t);
    assert!(sample(0.0)[0] < sample(0.95)[0]);
    let Pass::Rake(comb) = &passes[1] else {
        panic!()
    };
    let center = Vec2::new(0.06, 0.04);
    let displaced = center + (center - comb.before(center));
    assert_eq!(bath().trace(&passes, displaced), sample(0.0));
    assert_ne!(bath().trace(&passes, center), sample(0.0));
    // Equal increments in squared radius sample equal areas.
    let mean = (0..10000)
        .map(|i| {
            let t = (i as f64 + 0.5) / 10000.0;
            deposit.peak * (-deposit.shape * t).exp()
        })
        .sum::<f64>()
        / 10000.0;
    assert!((mean - 1.0).abs() < 1e-7);
}

#[test]
fn load_and_pressure_control_area_and_the_thicker_bath_pulls_less() {
    let radius_sq = |stroke: &str| {
        let passes = prepare(&score(stroke));
        let Pass::Scatter(drops, _) = &passes[0] else {
            panic!()
        };
        assert_eq!(drops.len(), 1);
        drops[0].radius_sq
    };
    let spread = radius_sq(DROP);
    assert!((radius_sq(&DROP.replace("1.2e-7", "2.4e-7")) / spread - 2.0).abs() < 1e-12);
    assert!(radius_sq(&DROP.replace("0 1", "0 .4")) < spread);

    let painting = score(&sweep("flat-hog", "M0 .04 H.12"));
    let mark = &painting.marks[0];
    let source = Source {
        mark,
        tool: &library().tools[&mark.tool],
        route: Route::new(mark, painting.header.cell),
        seed: painting.header.seed,
    };
    let pull = |bath: &Marbling| {
        let comb = Comb::pass(bath, &source, &painting.header).unwrap();
        let between_teeth = Vec2::new(0.06, 0.04 + bath.comb_pitch / 2.0);
        (comb.before(between_teeth) - between_teeth).hypot()
    };
    let mut thicker = bath().clone();
    thicker.viscosity *= 2.0;
    assert!(pull(&thicker) < pull(bath()));
    thicker.speed *= 2.0;
    assert_eq!(pull(&thicker), pull(bath()));
}

#[test]
fn a_lifted_brush_keeps_its_ink_until_it_touches_or_is_cleaned() {
    let painting = score(&DROP.replace("0 1", "0 0"));
    let mut state = Bath::new(&painting.header, library()).unwrap();
    let mut loaded = painting.marks[0].clone();
    loaded.brush = Some(1);
    state.add(&loaded).unwrap();
    assert!(state.passes.is_empty());
    assert_eq!(
        state.brushes().used().next().unwrap().1.volume(),
        loaded.load
    );

    let mut tap = loaded.clone();
    tap.pressure = score(DROP).marks[0].pressure.clone();
    tap.load = 0.0;
    tap.pigments.clear();
    let mut wash = Cleaning {
        after: 1,
        start: 0.0,
        brushes: vec![(loaded.tool.clone(), 1), ("missing".to_owned(), 1)],
    };
    assert!(state.clean(&wash).is_err());
    let mut used = state.clone();
    used.add(&tap).unwrap();
    assert!(matches!(used.passes.as_slice(), [Pass::Scatter(..)]));
    wash.brushes.pop();
    state.clean(&wash).unwrap();
    state.add(&tap).unwrap();
    assert!(state.passes.is_empty());
    assert!(state.brushes().used().next().is_none());
}

#[test]
fn the_config_rejects_mixed_models_and_unknown_fields() {
    let mut lib = Library::default();
    for (config, extra) in [
        (
            include_str!("../../../../configs/media/oil.toml"),
            "viscosity = 0.0004",
        ),
        (
            include_str!("../../../../configs/media/marbling.toml"),
            "roughness = 0.5",
        ),
        (
            include_str!("../../../../configs/media/marbling.toml"),
            "com_pitch = 0.005",
        ),
    ] {
        assert!(
            lib.add(Kind::Medium, "bad", &format!("{extra}\n{config}"))
                .is_err()
        );
    }
}

#[test]
fn invalid_bath_dimensions_are_rejected() {
    let mut bad = bath().clone();
    bad.viscosity = 0.0;
    assert_eq!(bad.validate(), Err("viscosity"));
    bad.viscosity = bath().viscosity;
    bad.comb_width = bad.comb_pitch;
    assert_eq!(bad.validate(), Err("comb_width"));
}

#[test]
fn a_finite_stylus_moves_ink_locally_and_preserves_area() {
    let passes = prepare(&score(
        &(DROP.to_owned() + &sweep("round-hog", "M.05 .04 H.07").replace("0 .05", "0 1")),
    ));
    let Pass::Draw(stylus) = &passes[1] else {
        panic!()
    };
    let end = Vec2::new(0.07, 0.04);
    assert!((stylus.before(end) - Vec2::new(0.05, 0.04)).hypot() < 1e-10);
    let far = Vec2::new(0.0, 0.0);
    assert_eq!(stylus.before(far), far);
    let mut worst = 0.0_f64;
    for i in 0..20 {
        for j in 1..10 {
            let p = Vec2::new(0.0503 + i as f64 * 0.001, 0.0401 + j as f64 * 0.001);
            worst = worst.max((determinant(p, |q| stylus.before(q)) - 1.0).abs());
        }
    }
    eprintln!("max local area error {worst:e}");
    assert!(worst < 0.001, "area error {worst}");
}
