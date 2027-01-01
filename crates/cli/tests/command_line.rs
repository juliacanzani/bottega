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

/// Performs the example and returns the file's bytes.
fn render_example(out: &Path) -> Vec<u8> {
    let run = bottega(&[
        "render",
        "examples/one-stroke.svg",
        "--out",
        out.to_str().unwrap(),
    ]);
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
    let first = render_example(&folder.path().join("first.png"));
    let second = render_example(&folder.path().join("second.png"));
    assert!(first == second, "two renders of one file differ");

    let mut reader = png::Decoder::new(std::io::Cursor::new(first))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!((info.width, info.height), (1600, 1000));

    // Across the thick start of the stroke the paint is one color, so any
    // change in brightness is light on ridges.
    let brightness: Vec<u32> = (500..530)
        .map(|y| {
            let pixel = &pixels[(y * 1600 + 350) * 4..][..3];
            assert!(pixel[2] > pixel[0] + 40, "not blue at row {y}: {pixel:?}");
            pixel.iter().map(|&v| u32::from(v)).sum()
        })
        .collect();
    let range = brightness.iter().max().unwrap() - brightness.iter().min().unwrap();
    assert!(range > 30, "the stroke looks flat: {brightness:?}");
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
