use bottega_score::{
    Cleaning, Error, Header, Preview, Step, append, append_cleaning, check_append_only, new_file,
    parse,
};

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
            "b:brushes=\"round-hog\"",
            "unknown attribute brushes",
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
        ("b:load", "b:brush=\"0\" b:load", "whole number from 1 up"),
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
        bare: false,
    };
    let marks: Vec<_> = example.marks.iter().map(|m| (m.clone(), preview)).collect();
    let once = append(&empty, &marks);
    assert_eq!(parse(&once).unwrap(), example);
    assert!(once.contains("stroke=\"#4f5ab8\""));
    let twice = append(&once, &marks);
    assert_eq!(check_append_only(&once, &twice), Ok(()));
    assert_eq!(parse(&twice).unwrap().marks.len(), 2);
}

#[test]
fn brushes_have_numbers_and_can_be_cleaned() {
    let one = ONE_STROKE.replace("b:load", "b:brush=\"2\" b:load");
    let painting = parse(&one).unwrap();
    assert_eq!(painting.marks[0].brush, Some(2));

    let brushes = vec![("round-hog".to_owned(), 2), ("flat-hog".to_owned(), 1)];
    let mut cleaning = Cleaning {
        after: 1,
        brushes,
        start: 30.0,
    };
    let cleaned = append_cleaning(&one, &cleaning);
    assert_eq!(check_append_only(&one, &cleaned), Ok(()));
    assert_eq!(parse(&cleaned).unwrap().cleanings, [cleaning.clone()]);

    // A mark reads back with its number, and time counts cleanings too.
    let preview = Preview {
        color: [0; 3],
        width: 0.012,
        round: true,
        bare: false,
    };
    let mut mark = painting.marks[0].clone();
    let early = append(&cleaned, &[(mark.clone(), preview)]);
    assert!(problem(&early).contains("time runs backwards, from 30 s to 0 s"));
    mark.start = 30.0;
    let later = append(&cleaned, &[(mark.clone(), preview)]);
    assert_eq!(parse(&later).unwrap().marks[1].brush, Some(2));

    mark.brush = None;
    let mixed = append(&cleaned, &[(mark, preview)]);
    assert!(problem(&mixed).contains("every mark has a brush number or none"));
    cleaning.start = 0.0;
    let without = append_cleaning(ONE_STROKE, &cleaning);
    assert!(problem(&without).contains("only brushes with numbers"));
    let off = one.replace("constraints=\"on\"", "constraints=\"off\"");
    assert!(problem(&off).contains("with constraints off"));
}

#[test]
fn a_file_names_its_performer_unless_it_is_a_material() {
    let usual = parse(ONE_STROKE).unwrap().header;
    assert_eq!(usual.performer, "material");
    assert!(!new_file(&usual, [255; 3]).contains("performer"));

    let other = Header {
        performer: "theremin".to_owned(),
        ..usual
    };
    let text = new_file(&other, [255; 3]);
    assert_eq!(parse(&text).unwrap().header, other);
}

#[test]
fn steps_come_in_the_order_of_the_file() {
    let mut painting = parse(ONE_STROKE).unwrap();
    let mark = painting.marks[0].clone();
    painting.marks = vec![mark.clone(), mark];
    painting.cleanings = [0, 1, 1, 2]
        .map(|after| Cleaning {
            after,
            brushes: vec![("round-hog".to_owned(), 1)],
            start: 0.0,
        })
        .to_vec();
    let order: String = painting
        .steps()
        .map(|step| match step {
            Step::Mark(_) => 'm',
            Step::Clean(_) => 'c',
        })
        .collect();
    assert_eq!(order, "cmccmc");
}

#[test]
fn a_handle_leans_some_way_by_some_degrees() {
    let with = |lean: &str| {
        let leaning = mark(0.0).replace(" b:start", &format!(" {lean} b:start"));
        grown(&[0.0]).replace(&mark(0.0), &leaning)
    };
    let text = with("b:tilt=\"0 0, 1 60\" b:lean=\"0 350, 1 370\" b:angle=\"0 -45\"");
    let painting = parse(&text).unwrap();
    let lean = painting.marks[1].lean.clone().unwrap();
    assert_eq!(lean.at(0.5), (30.0, 360.0));
    let preview = Preview {
        color: [0; 3],
        width: 0.01,
        round: true,
        bare: false,
    };
    let written = append(&grown(&[]), &[(painting.marks[1].clone(), preview)]);
    let read = parse(&written).unwrap().marks[1].clone();
    assert_eq!(read.lean, Some(lean));
    assert_eq!(read.angle.unwrap().at(0.3), -45.0);
    assert!(problem(&with("b:angle=\"0 flat\"")).contains("angle must read"));

    assert!(problem(&with("b:tilt=\"0 30\"")).contains("both or neither"));
    assert!(problem(&with("b:lean=\"0 30\"")).contains("both or neither"));
    for bad in ["0 81", "0 -1", "0.5 10, 0.2 10", "0 steep"] {
        let text = with(&format!("b:tilt=\"{bad}\" b:lean=\"0 0\""));
        assert!(problem(&text).contains("tilt and lean must read"), "{bad}");
    }
}
