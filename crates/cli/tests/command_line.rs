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
fn marbling_can_replay_a_brush_score_without_editing_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("score.svg");
    let file = path.to_str().unwrap();
    let source = fs::read_to_string(repository().join("examples/one-stroke.svg")).unwrap();
    // Keep the test small but use a real pressure curve and cubic path.
    let source = source.replace("0.0001\"", "0.0005\"");
    fs::write(file, &source).unwrap();
    let render = |options: &[&str]| {
        let mut args = vec![
            "render",
            file,
            "--region",
            "10,10,140,80",
            "--longest",
            "140",
        ];
        args.extend(options);
        let result = bottega(&args);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(String::from_utf8_lossy(&result.stdout).contains("140 x 80 pixels"));
        fs::read(path.with_extension("png")).unwrap()
    };
    let first = render(&["--medium", "marbling"]);
    assert_eq!(fs::read_to_string(file).unwrap(), source);
    let refused = bottega(&["render", file, "--medium", "marbling", "--out", file]);
    assert!(!refused.status.success());
    assert_eq!(fs::read_to_string(file).unwrap(), source);

    let explicit = source.replace(r#"b:medium="oil""#, r#"b:medium="marbling""#);
    fs::write(file, explicit).unwrap();
    assert!(first == render(&[]));
    assert!(first != render(&["--light", "raking"]));
    assert!(
        bottega(&["validate", "examples/nonpareil.svg"])
            .status
            .success()
    );
}

#[test]
fn a_performer_that_does_not_exist_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("odd.svg");
    let text = fs::read_to_string(repository().join("examples/one-stroke.svg")).unwrap();
    let odd = text.replace("b:support", "b:performer=\"theremin\" b:support");
    fs::write(&file, odd).unwrap();
    let refused = bottega(&["render", file.to_str().unwrap()]);
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("no performer named theremin"));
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
