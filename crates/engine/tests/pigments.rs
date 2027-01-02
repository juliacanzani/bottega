//! The shipped pigments against measurements of the paints they stand for.

use std::path::Path;

use bottega_engine::{Kind, Library};
use serde_json::Value;

type Lab = [f64; 3];

/// Ours, and the measured paint's number in its maker's range.
const PAINTS: [(&str, &str); 11] = [
    ("phthalo-blue", "209"),
    ("alizarin-crimson", "302"),
    ("burnt-sienna", "125"),
    ("burnt-umber", "126"),
    ("cadmium-red", "504"),
    ("cadmium-yellow", "402"),
    ("ivory-black", "129"),
    ("quinacridone-purple", "322"),
    ("ultramarine", "113"),
    ("yellow-ochre", "119"),
    ("titanium-white", "101"),
];

/// Largest color difference allowed (CIEDE2000). About 1 to 2 can just be
/// seen. Phthalo blue is the worst: its tints lie outside sRGB.
const TENTH: f64 = 5.0;
const TINTS: f64 = 6.5;

#[test]
fn mixes_with_white_match_the_measured_paints() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |path: &str| std::fs::read_to_string(root.join(path)).unwrap();
    let data: Value =
        serde_json::from_str(&read("research/data/michael-harding-oils.json")).unwrap();
    let mut library = Library::default();
    for (name, _) in PAINTS {
        let toml = read(&format!("configs/pigments/{name}.toml"));
        library.add(Kind::Pigment, name, &toml).unwrap();
    }

    for (name, number) in PAINTS {
        let paint = data["paints"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["name"].as_str().unwrap().starts_with(number))
            .unwrap();
        let share = |part: f64| {
            let white = ("titanium-white".to_owned(), 1.0 - part);
            lab(library.mixture_color(&[(name.to_owned(), part), white]))
        };
        let masstone = difference(share(1.0), triple(&paint["masstone_lab"]));
        // What sRGB cannot show is cut off, which costs cadmium yellow most.
        assert!(masstone < 3.0, "{name} at full strength: {masstone:.1}");

        let Some(tints) = paint["tints_lab"].as_array() else {
            continue;
        };
        let tints: Vec<Lab> = tints.iter().map(triple).collect();
        let lightness = paint["one_to_ten_L"].as_f64().unwrap();
        let tenth = tints.iter().find(|t| t[0] == lightness).unwrap();
        let tenth = difference(share(0.1), *tenth);

        // The other tints have no known share of paint, so each is held
        // against the nearest mix of any share.
        let path: Vec<Lab> = (0..=100)
            .map(|i| share(0.003_f64.powf(f64::from(i) / 100.0)))
            .collect();
        let nearest = |tint: &Lab| {
            path.iter()
                .map(|mix| difference(*mix, *tint))
                .fold(f64::INFINITY, f64::min)
        };
        let mean = tints.iter().map(nearest).sum::<f64>() / tints.len() as f64;
        println!("{name}: masstone {masstone:.1}, one tenth {tenth:.1}, tints {mean:.1}");
        assert!(tenth < TENTH, "{name} at one tenth: {tenth:.1}");
        assert!(mean < TINTS, "{name} tints: {mean:.1}");
    }
}

fn triple(value: &Value) -> Lab {
    std::array::from_fn(|i| value[i].as_f64().unwrap())
}

/// sRGB to CIELAB under D50, adapted from D65 by Bradford.
fn lab(srgb: [u8; 3]) -> Lab {
    const TO_XYZ_D50: [[f64; 3]; 3] = [
        [0.436_074_7, 0.385_064_9, 0.143_080_4],
        [0.222_504_5, 0.716_878_6, 0.060_616_9],
        [0.013_932_2, 0.097_104_5, 0.714_173_3],
    ];
    const WHITE: [f64; 3] = [0.964_22, 1.0, 0.825_21];
    let linear = srgb.map(|v| {
        let v = f64::from(v) / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    let [x, y, z]: [f64; 3] = std::array::from_fn(|i| {
        let sum: f64 = TO_XYZ_D50[i].iter().zip(linear).map(|(m, v)| m * v).sum();
        let t = sum / WHITE[i];
        if t > 216.0 / 24389.0 {
            t.cbrt()
        } else {
            (24389.0 / 27.0 * t + 16.0) / 116.0
        }
    });
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

/// CIEDE2000.
fn difference([l1, a1, b1]: Lab, [l2, a2, b2]: Lab) -> f64 {
    let fade = |c: f64| (c.powi(7) / (c.powi(7) + 25.0_f64.powi(7))).sqrt();
    let g = 1.5 - 0.5 * fade(f64::midpoint(a1.hypot(b1), a2.hypot(b2)));
    let (a1, a2) = (a1 * g, a2 * g);
    let (c1, c2) = (a1.hypot(b1), a2.hypot(b2));
    let hue = |a: f64, b: f64| b.atan2(a).to_degrees().rem_euclid(360.0);
    let (h1, h2) = (hue(a1, b1), hue(a2, b2));
    let turn = (h2 - h1 + 180.0).rem_euclid(360.0) - 180.0;
    let h = h1 + turn / 2.0;
    let (l, c) = (f64::midpoint(l1, l2), f64::midpoint(c1, c2));
    let cos = |degrees: f64| degrees.to_radians().cos();
    let t = 1.0 - 0.17 * cos(h - 30.0) + 0.24 * cos(2.0 * h) + 0.32 * cos(3.0 * h + 6.0)
        - 0.2 * cos(4.0 * h - 63.0);
    let off = (l - 50.0).powi(2);
    let lightness = (l2 - l1) / (1.0 + 0.015 * off / (20.0 + off).sqrt());
    let chroma = (c2 - c1) / (1.0 + 0.045 * c);
    let hue = 2.0 * (c1 * c2).sqrt() * (turn / 2.0).to_radians().sin() / (1.0 + 0.015 * c * t);
    let bend = 60.0 * (-((h.rem_euclid(360.0) - 275.0) / 25.0).powi(2)).exp();
    let twist = -2.0 * fade(c) * bend.to_radians().sin();
    (lightness.powi(2) + chroma.powi(2) + hue.powi(2) + twist * chroma * hue).sqrt()
}
