use bottega_score::{Error, Preview, append, check_append_only, new_file, parse};

const ONE_STROKE: &str = include_str!("../../../examples/one-stroke.svg");

fn mark(start: f64) -> String {
    format!(
        "  <path d=\"M 0.1 0.05 h 0.02\" b:tool=\"round-hog\" b:pigments=\"ultramarine 1\" \
         b:load=\"1e-7\" b:pressure=\"0 1\" b:start=\"{start}\"/>\n"
    )
}

/// The example with marks added at the end.
fn grown(starts: &[f64]) -> String {
    let marks: String = starts.iter().map(|&s| mark(s)).collect();
    ONE_STROKE.replace("</svg>", &format!("{marks}</svg>"))
}

fn problem(text: &str) -> String {
    parse(text).unwrap_err().to_string()
}

#[test]
fn reads_the_example() {
    let painting = parse(ONE_STROKE).unwrap();
    assert_eq!(painting.header.support, "primed-canvas");
    assert_eq!((painting.header.width, painting.header.height), (0.16, 0.1));
    let mark = &painting.marks[0];
    assert_eq!(mark.pigments[1], ("titanium-white".to_owned(), 1.0));
    assert_eq!(mark.load, 2.4e-7);
    assert_eq!(mark.pressure.at(0.0), 0.5);
    assert_eq!(mark.pressure.at(0.15), 1.0);
    assert!((mark.pressure.at(0.9) - 0.55).abs() < 1e-12);
    assert_eq!(mark.pressure.at(1.0), 0.2);
}

#[test]
fn rejects_time_running_backwards() {
    assert!(parse(&grown(&[10.0, 10.0, 25.0])).is_ok());
    assert_eq!(
        parse(&grown(&[10.0, 9.0])),
        Err(Error::TimeBackwards {
            line: 7,
            before: 10.0,
            after: 9.0
        })
    );
}

#[test]
fn a_studio_file_may_only_grow_at_the_end() {
    let before = grown(&[10.0]);
    assert_eq!(check_append_only(&before, &before), Ok(()));
    assert_eq!(check_append_only(&before, &grown(&[10.0, 20.0])), Ok(()));

    let edited = grown(&[10.0, 20.0]).replace("2.4e-7", "2.5e-7");
    assert_eq!(
        check_append_only(&before, &edited),
        Err(Error::NotAppended { line: 5 })
    );
    let inserted = grown(&[5.0, 10.0]);
    assert_eq!(
        check_append_only(&before, &inserted),
        Err(Error::NotAppended { line: 6 })
    );
    assert!(
        check_append_only(&before, ONE_STROKE).is_err(),
        "a mark was removed"
    );
}

#[test]
fn rejects_what_the_engine_could_not_perform() {
    assert!(problem("<svg>").starts_with("not well-formed"));
    for (from, to, expected) in [
        ("b:seed=\"1\"", "", "line 1: seed is missing"),
        (
            "b:constraints=\"on\"",
            "b:constraints=\"yes\"",
            "constraints must be",
        ),
        (
            "b:cell=\"0.0001\"",
            "b:cell=\"0\"",
            "cell must be above zero",
        ),
        ("0 0 0.16 0.1\"", "0 0 0.16\"", "viewBox must be"),
        (
            "b:tool=\"round-hog\"",
            "b:brush=\"round-hog\"",
            "unknown attribute brush",
        ),
        (
            "b:load=\"2.4e-7\"",
            "b:load=\"NaN\"",
            "load must be a number",
        ),
        ("0.15 1,", "0.15 1.2,", "pressure must read"),
        ("0.15 1,", "0 1,", "pressure must read"),
        ("ultramarine 1,", "titanium-white 2,", "each named once"),
        (
            "M 0.02 0.065 C",
            "M 0 0 h 1 M 0.02 0.065 C",
            "one unbroken path",
        ),
        (
            "fill=\"none\"",
            "transform=\"scale(2)\"",
            "transform is not allowed",
        ),
        ("<path", "<g/><path", "unexpected <g>"),
    ] {
        let text = ONE_STROKE.replace(from, to);
        assert_ne!(text, ONE_STROKE, "{from} is not in the example");
        let problem = problem(&text);
        assert!(problem.contains(expected), "{to}: {problem}");
    }
}

#[test]
fn what_is_written_reads_back_and_only_adds() {
    let example = parse(ONE_STROKE).unwrap();
    let empty = new_file(&example.header, [236, 231, 218]);
    assert_eq!(parse(&empty).unwrap().header, example.header);

    let preview = Preview {
        color: [79, 90, 184],
        width: 0.012,
        round: true,
    };
    let marks: Vec<_> = example.marks.iter().map(|m| (m.clone(), preview)).collect();
    let once = append(&empty, &marks);
    assert_eq!(parse(&once).unwrap(), example);
    assert!(once.contains("stroke=\"#4f5ab8\""));
    let twice = append(&once, &marks);
    assert_eq!(check_append_only(&once, &twice), Ok(()));
    assert_eq!(parse(&twice).unwrap().marks.len(), 2);
}
