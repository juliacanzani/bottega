//! Runs the built program on real files. Rendering needs a graphics device; a
//! software one will do.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn bottega(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bottega"))
        .current_dir(repository())
        .args(arguments)
        .output()
        .unwrap()
}

/// Performs the example under a light and returns the picture's bytes.
fn render_example(out: &Path, light: &[&str]) -> Vec<u8> {
    let mut arguments = vec![
        "render",
        "examples/one-stroke.svg",
        "--out",
        out.to_str().unwrap(),
    ];
    arguments.extend(light);
    let run = bottega(&arguments);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    fs::read(out).unwrap()
}

#[test]
fn renders_the_example_the_same_twice_with_visible_relief() {
    let folder = tempfile::tempdir().unwrap();
    let first = render_example(&folder.path().join("first.png"), &[]);
    let second = render_example(&folder.path().join("second.png"), &[]);
    assert!(first == second, "two renders of one file differ");

    let mut reader = png::Decoder::new(std::io::Cursor::new(first))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!((info.width, info.height), (1600, 1000));

    // From side to side of the stroke's thick start the paint is one color, so
    // any change in brightness is light on ridges.
    let brightness: Vec<u32> = (0..1000)
        .map(|y| &pixels[(y * 1600 + 350) * 3..][..3])
        .filter(|pixel| pixel[2] > pixel[0].saturating_add(40))
        .map(|pixel| pixel.iter().map(|&v| u32::from(v)).sum())
        .collect();
    assert!(brightness.len() > 90, "the stroke is missing");
    let inside = &brightness[12..brightness.len() - 12];
    let range = inside.iter().max().unwrap() - inside.iter().min().unwrap();
    assert!(range > 50, "the stroke looks flat: {inside:?}");
}

#[test]
fn a_light_changes_the_picture_and_not_the_painting() {
    let folder = tempfile::tempdir().unwrap();
    let under = |name: &str, light: &[&str]| render_example(&folder.path().join(name), light);
    let raking = under("raking.png", &["--light", "raking"]);
    assert!(raking == under("again.png", &["--light", "raking"]));
    let standard = under("standard.png", &["--light", "standard"]);
    assert!(raking != standard);
    assert!(
        standard == under("default.png", &[]),
        "no light named means the standard one"
    );

    let unknown = bottega(&["render", "examples/one-stroke.svg", "--light", "moon"]);
    assert!(!unknown.status.success());
    assert!(String::from_utf8_lossy(&unknown.stderr).contains("no light named moon"));
}

#[test]
fn the_same_svg_can_be_performed_in_either_medium() {
    let folder = tempfile::tempdir().unwrap();
    let score = folder.path().join("same.svg");
    let original = fs::read_to_string(repository().join("examples/one-stroke.svg")).unwrap();
    fs::write(&score, &original).unwrap();
    let render = |options: &[&str]| {
        let mut args = vec!["render", score.to_str().unwrap(), "--longest", "176"];
        args.extend(options);
        let result = bottega(&args);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        fs::read(score.with_extension("png")).unwrap()
    };
    let oil = render(&[]);
    let plasma = render(&["--medium", "plasma"]);
    assert!(plasma != oil);
    assert_eq!(fs::read_to_string(&score).unwrap(), original);
    // Flat SVG appearance is irrelevant to both performances.
    let native = original
        .replace("medium=\"oil\"", "medium=\"plasma\"")
        .replace("#4f5ab8", "#000000")
        .replace("#ece7da", "#ff00ff");
    fs::write(&score, native).unwrap();
    assert!(plasma == render(&[]));
    assert!(oil == render(&["--medium", "oil"]));
}

#[test]
fn plasma_encodes_each_sampled_phase_once() {
    check_animation("plasma");
}

#[test]
fn diffraction_encodes_each_sampled_phase_once() {
    check_animation("diffraction");
}

fn check_animation(medium: &str) {
    let folder = tempfile::tempdir().unwrap();
    let frame = |name: &str, extra: &[&str]| {
        let mut args = vec![
            "--medium",
            medium,
            "--region",
            "20,20,80,50",
            "--longest",
            "160",
        ];
        args.extend(extra);
        let bytes = render_example(&folder.path().join(name), &args);
        png::Decoder::new(std::io::Cursor::new(bytes))
            .read_info()
            .unwrap()
    };
    let mut animation = frame("loop.png", &["--frames", "4"]);
    let info = animation.info();
    assert_eq!((info.width, info.height), (160, 100));
    let control = info.animation_control.unwrap();
    assert_eq!((control.num_frames, control.num_plays), (4, 0));
    let mut rgba = vec![0; animation.output_buffer_size().unwrap()];
    let mut last = Vec::new();
    for phase in ["0", "0.25", "0.5", "0.75"] {
        animation.next_frame(&mut rgba).unwrap();
        let delay = animation.info().frame_control.unwrap();
        assert_eq!(delay.delay_num, delay.delay_den);
        let mut still = frame("still.png", &["--phase", phase]);
        let mut rgb = vec![0; still.output_buffer_size().unwrap()];
        still.next_frame(&mut rgb).unwrap();
        assert!(
            rgba.as_chunks::<4>()
                .0
                .iter()
                .zip(rgb.as_chunks::<3>().0)
                .all(|(a, b)| &a[..3] == b && a[3] == 255)
        );
        assert!(last != rgb);
        last = rgb;
    }
}

#[test]
fn rendering_refuses_incompatible_controls_and_preserves_the_source() {
    let folder = tempfile::tempdir().unwrap();
    let score = folder.path().join("painting.svg");
    let original = include_str!("../../../examples/crosscurrents.svg");
    fs::write(&score, original).unwrap();
    let file = score.to_str().unwrap();
    for extra in [
        &["--light", "raking"][..],
        &["--medium", "diffraction", "--light", "raking"],
        &["--medium", "oil", "--frames", "2"],
        &["--medium", "no-such-medium"],
        &["--phase", "NaN"],
        &["--phase", "1.1"],
        &["--frames", "1"],
        &["--region", "999,999,1,1"],
        &["--out", file],
    ] {
        let mut args = vec!["render", file];
        args.extend(extra);
        assert!(!bottega(&args).status.success(), "{args:?}");
    }
    assert_eq!(fs::read_to_string(&score).unwrap(), original);
    assert!(!score.with_extension("png").exists());
}

#[test]
fn flow_paintings_come_out_as_they_were_kept() {
    let folder = tempfile::tempdir().unwrap();
    // All but the header, which names the engine version.
    let marks = |text: &str| text.split_once("<rect").unwrap().1.to_owned();
    for style in ["long", "short", "angular"] {
        let file = folder.path().join(style);
        let flow = |extra: &[&str]| {
            let mut arguments = vec!["flow", file.to_str().unwrap(), "--style", style];
            arguments.push("--no-picture");
            arguments.extend(extra);
            bottega(&arguments)
        };
        assert!(flow(&[]).status.success());
        let kept = repository().join(format!("examples/flow-{style}.svg"));
        let (made, kept) = (fs::read_to_string(&file), fs::read_to_string(kept));
        assert!(
            marks(&made.unwrap()) == marks(&kept.unwrap()),
            "{style} changed"
        );

        assert!(!flow(&[]).status.success(), "it wrote over a painting");
        fs::remove_file(&file).unwrap();
        let unknown = flow(&["--color", "mauve 1"]);
        assert!(String::from_utf8_lossy(&unknown.stderr).contains("no pigment named mauve"));
    }
}

#[test]
fn validate_accepts_growth_and_refuses_an_edit() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("edited.svg");
    let example = fs::read_to_string(repository().join("examples/one-stroke.svg")).unwrap();
    fs::write(&file, example.replace("2.4e-7", "9e-7")).unwrap();
    let file = file.to_str().unwrap();

    assert!(bottega(&["validate", file]).status.success());
    assert!(
        bottega(&["validate", file, "--since", file])
            .status
            .success()
    );
    let edited = bottega(&["validate", file, "--since", "examples/one-stroke.svg"]);
    assert!(!edited.status.success());
    assert!(String::from_utf8_lossy(&edited.stderr).contains("only grow at the end"));
}
