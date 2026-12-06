use omstr_edit::description_lines::{apply, DescriptionLinesError, DescriptionLinesFailure};
use omstr_model::control_description::{ControlDescription, DescriptionDimensions, DescriptionInstruction, DescriptionPlacement};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::MapPoint;

fn event() -> Event {
    let mut event = Event::new("Test", 10000);
    event.controls = vec![
        Control::new(ControlID::new("s"), "S1", ControlKind::Start, MapPoint::new(0.0, 0.0)),
        Control::new(ControlID::new("c"), "31", ControlKind::Control, MapPoint::new(10.0, 0.0)),
        Control::new(ControlID::new("f"), "F1", ControlKind::Finish, MapPoint::new(20.0, 0.0)),
    ];
    let mut course = Course::new(CourseID::new("A"), "A", 10000);
    course.elements = ["s", "c", "f"]
        .into_iter()
        .map(|id| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("A-{id}")), ControlID::new(id))))
        .collect();
    event.courses = vec![course];
    event
}

fn lines(rows: &[&[&str]]) -> String {
    rows.iter().map(|row| row.join("\t")).collect::<Vec<_>>().join("\n")
}

fn description_of(event: &Event, id: &str) -> ControlDescription {
    event.control(&ControlID::new(id)).unwrap().description.clone()
}

fn course_a(event: &Event) -> &Course {
    event.course(&CourseID::new("A")).unwrap()
}

fn line_error(result: Result<Event, DescriptionLinesFailure>) -> DescriptionLinesError {
    result.unwrap_err().line_error().cloned().expect("a line error")
}

fn instruction(symbol: &str, length: Option<f64>) -> DescriptionInstruction {
    DescriptionInstruction { symbol: symbol.to_string(), length }
}

#[test]
fn every_statement_is_applied_through_the_editing_commands() {
    let text = lines(&[
        &["# comment"],
        &[],
        &["control", "31", "0.2NE", "1.8", "8.5", "2|3", "12.1NE", "13.1"],
        &["control", "S1", "-", "5.2", "-", "-", "12.10", "-"],
        &["after", "A", "31", "15.1", "120"],
        &["finish", "A", "16.2"],
        &["place", "A", "10", "-20", "6"],
    ]);
    let applied = apply(&text, &event()).unwrap();
    assert_eq!(
        description_of(&applied, "c"),
        ControlDescription {
            similar: Some("0.2NE".into()),
            feature: Some("1.8".into()),
            appearance: Some("8.5".into()),
            dimensions: Some(DescriptionDimensions::Text("2|3".into())),
            location: Some("12.1NE".into()),
            other: Some("13.1".into()),
        }
    );
    assert_eq!(description_of(&applied, "s").feature.as_deref(), Some("5.2"));
    assert_eq!(description_of(&applied, "s").location.as_deref(), Some("12.10"));
    let course = course_a(&applied);
    assert_eq!(course.course_controls()[1].instruction_after, Some(instruction("15.1", Some(120.0))));
    assert_eq!(course.finish_instruction, Some(instruction("16.2", None)));
    assert_eq!(course.description_placement, Some(DescriptionPlacement { top_left: MapPoint::new(10.0, -20.0), cell_size: 6.0 }));
}

#[test]
fn a_size_symbol_in_column_f_is_stored_as_a_symbol() {
    let applied = apply(&lines(&[&["control", "31", "-", "1.8", "-", "11.1", "-", "-"]]), &event()).unwrap();
    assert_eq!(description_of(&applied, "c").dimensions, Some(DescriptionDimensions::Symbol("11.1".into())));
}

#[test]
fn a_size_that_spells_another_columns_symbol_id_is_stored_as_text() {
    let applied = apply(&lines(&[&["control", "31", "-", "1.8", "-", "1.5", "-", "-"]]), &event()).unwrap();
    assert_eq!(description_of(&applied, "c").dimensions, Some(DescriptionDimensions::Text("1.5".into())));
}

#[test]
fn a_symbol_from_another_column_stops_with_its_line() {
    let text = lines(&[&["control", "31", "-", "1.8", "-", "-", "-", "-"], &["control", "31", "-", "12.1NE", "-", "-", "-", "-"]]);
    assert_eq!(line_error(apply(&text, &event())), DescriptionLinesError { line: 2, message: "12.1NE is not a column D symbol".into() });
}

#[test]
fn the_distance_to_the_start_triangle_goes_only_after_the_start_that_opens_the_course() {
    let applied = apply(&lines(&[&["after", "A", "S1", "14.1", "150"]]), &event()).unwrap();
    assert_eq!(course_a(&applied).course_controls()[0].instruction_after, Some(instruction("14.1", Some(150.0))));
    assert_eq!(line_error(apply(&lines(&[&["after", "A", "31", "14.1", "150"]]), &event())).message, "14.1 is not a column instruction symbol");
}

#[test]
fn unknown_codes_courses_and_statements_are_refused() {
    let cases: [(&[&str], &str); 6] = [
        (&["control", "99", "-", "-", "-", "-", "-", "-"], "no control with code 99"),
        (&["after", "B", "31", "15.1"], "no course named B"),
        (&["after", "A", "31", "16.3"], "16.3 is not a column instruction symbol"),
        (&["finish", "A", "16.3", "-5"], "length -5 is not a positive number of metres"),
        (&["place", "A", "0", "0", "0"], "cell size 0 is not positive"),
        (&["descriptions"], "unknown statement descriptions"),
    ];
    for (row, message) in cases {
        assert_eq!(line_error(apply(&lines(&[row]), &event())).message, message, "{row:?}");
    }
}

#[test]
fn the_error_reads_with_its_line_number() {
    assert_eq!(DescriptionLinesError { line: 3, message: "no course named B".into() }.to_string(), "line 3: no course named B");
}

#[test]
fn every_newline_of_foundation_starts_a_line_and_a_crlf_counts_as_two() {
    let unknown = "nothing";
    for separator in ["\n", "\u{000B}", "\u{000C}", "\r", "\u{0085}", "\u{2028}", "\u{2029}"] {
        let text = format!("# one{separator}{unknown}");
        assert_eq!(line_error(apply(&text, &event())).line, 2, "{separator:?}");
    }
    assert_eq!(line_error(apply(&format!("# one\r\n{unknown}"), &event())).line, 3);
    let joined = line_error(apply(&format!("x\u{001C}{unknown}"), &event()));
    assert_eq!((joined.line, joined.message), (1, format!("unknown statement x\u{001C}{unknown}")));
}

#[test]
fn the_comment_mark_cuts_the_line_unless_a_mark_combines_with_it() {
    let applied = apply("finish\tA\t16.2\t# 60", &event()).unwrap();
    assert_eq!(course_a(&applied).finish_instruction, Some(instruction("16.2", None)));
    assert_eq!(line_error(apply("finish\tA\t16.2\t#\u{20E3}", &event())).message, "length #\u{20E3} is not a positive number of metres");
}

#[test]
fn cells_are_trimmed_of_foundation_whitespaces_but_not_of_newlines() {
    let applied = apply("\u{200B} after\t A\u{3000}\t\u{00A0}31\t15.1 \t 80\u{200B}\t", &event()).unwrap();
    assert_eq!(course_a(&applied).course_controls()[1].instruction_after, Some(instruction("15.1", Some(80.0))));
}

#[test]
fn codes_and_course_names_match_by_canonical_equivalence() {
    let mut base = event();
    base.controls[1].code = "\u{304C}".into();
    base.courses[0].name = "\u{30D0}".into();
    let applied = apply("after\t\u{30CF}\u{3099}\t\u{304B}\u{3099}\t15.1", &base).unwrap();
    assert_eq!(course_a(&applied).course_controls()[1].instruction_after, Some(instruction("15.1", None)));
}

#[test]
fn numbers_are_read_as_swift_reads_a_double() {
    let read = |cell: &str| {
        apply(&format!("place\tA\t{cell}\t0\t1"), &event()).ok().and_then(|applied| course_a(&applied).description_placement).map(|p| p.top_left.x)
    };
    let swift: [(&str, Option<f64>); 16] = [
        ("0x1p3", Some(8.0)),
        ("0x10", Some(16.0)),
        ("-0x1.8p1", Some(-3.0)),
        ("0x1P-1", Some(0.5)),
        ("0xAbp0", Some(171.0)),
        ("0x.8", Some(0.5)),
        ("0x1.", Some(1.0)),
        ("0xFFFFFFFFFFFFFFFFFFFF", Some(1.2089258196146292e24)),
        ("0x1.fffffffffffff8p0", Some(2.0)),
        ("1e-400", Some(0.0)),
        ("5.", Some(5.0)),
        ("0X10", None),
        ("0x", None),
        ("0x1p", None),
        ("0x1p1.5", None),
        ("1e", None),
    ];
    for (cell, expected) in swift {
        assert_eq!(read(cell), expected, "{cell}");
    }
    assert!(read("nan(0x5)").is_some_and(f64::is_nan));
    assert!(read("nan()").is_some_and(f64::is_nan));
    assert_eq!(read("nan(abc)"), None);
    assert_eq!(read("1e400"), Some(f64::INFINITY));
}

#[test]
fn a_code_that_is_on_the_course_twice_is_refused() {
    let mut base = event();
    let again = CourseElement::Control(CourseControl::new(CourseControlID::new("A-c2"), ControlID::new("c")));
    base.courses[0].elements.insert(2, again);
    assert_eq!(line_error(apply("after\tA\t31\t15.1", &base)).message, "31 is on A more than once");
    assert_eq!(line_error(apply("after\tA\t32\t15.1", &base)).message, "32 is not on A");
}

#[test]
fn a_statement_with_the_wrong_number_of_cells_says_what_it_expects() {
    let cases = [
        ("control\t31", "expected: control CODE C D E F G H (8 tab-separated cells)"),
        ("after\tA\t31", "expected: after COURSE CODE SYMBOL [METRES]"),
        ("finish\tA", "expected: finish COURSE SYMBOL [METRES]"),
        ("place\tA\t0\t0", "expected: place COURSE X Y CELL"),
        ("place\tA\tx\t0\t1", "expected: place COURSE X Y CELL"),
    ];
    for (text, message) in cases {
        assert_eq!(line_error(apply(text, &event())).message, message, "{text}");
    }
}
