mod support;

use omstr_edit::leg_editing::bends;
use omstr_edit::mask_lines::{apply, MaskLinesError};
use omstr_model::course_mask::{MapLength, MaskEditOperation, MaskShape, MaskStyle};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, Underlay, UnderlayID, UnderlayKind};
use omstr_model::forking::ForkID;
use omstr_model::north_lines::NorthLineSymbols;
use omstr_model::primitives::{MapPoint, MapRect};
use support::ids;

fn base_event() -> Event {
    let mut event = Event::new("Lines", 10000);
    event.controls = [(10.0, -30.0), (30.0, -30.0), (50.0, -30.0), (70.0, -30.0), (90.0, -30.0)]
        .into_iter()
        .enumerate()
        .map(|(offset, (x, y))| Control::new(ControlID::new(format!("c{offset}")), (31 + offset).to_string(), ControlKind::Control, MapPoint::new(x, y)))
        .collect();
    let mut template = Course::new(CourseID::new("t"), "T", 15000);
    template.print_area = Some(MapRect::new(0.0, -60.0, 100.0, 0.0));
    event.courses = vec![template];
    event
}

fn run(text: &str) -> Result<Event, MaskLinesError> {
    apply(text, &base_event(), &mut ids)
}

fn course_named<'a>(event: &'a Event, name: &str) -> &'a Course {
    event.courses.iter().find(|course| course.name == name).unwrap()
}

fn failure(text: &str) -> MaskLinesError {
    run(text).expect_err(text)
}

#[test]
fn statements_build_a_course_with_sections_edits_and_course_changes() {
    let text = "course W like T = 31 32 33 34 35   # a whole-course window
scale W 10000
section W 1 2 window R=60
section W 4 5 corridor W=80
opacity W 70
keep-clear W 40
edit W add-range rect 0,-60 20,-50
edit W remove-range circle 33:0,10 4
edit W add-white polygon 40,-55 60,-55 50,-45
edit W remove-white circle 80,-5 3
move 33 50,-40
bend 34 35 80,-20";
    let event = run(text).unwrap();
    let course = course_named(&event, "W");
    assert_eq!(course.print_scale, 10000);
    assert_eq!(course.print_area, Some(MapRect::new(0.0, -60.0, 100.0, 0.0)));
    assert_eq!(course.course_controls().iter().map(|control| control.control_id.raw_value()).collect::<Vec<_>>(), ["c0", "c1", "c2", "c3", "c4"]);
    let mask = course.mask.clone().unwrap();
    let tops: Vec<CourseControlID> = course.elements.iter().filter_map(|element| element.control().map(|control| control.id.clone())).collect();
    assert_eq!(mask.sections.iter().map(|section| section.first.clone()).collect::<Vec<_>>(), [tops[0].clone(), tops[3].clone()]);
    assert_eq!(mask.sections.iter().map(|section| section.last.clone()).collect::<Vec<_>>(), [tops[1].clone(), tops[4].clone()]);
    assert_eq!(mask.sections.iter().map(|section| section.style).collect::<Vec<_>>(), [MaskStyle::Window, MaskStyle::Corridor]);
    assert_eq!(mask.sections[0].radius, MapLength::metres(60.0));
    assert_eq!(mask.sections[1].width, MapLength::metres(80.0));
    assert_eq!(mask.white_opacity_percent, 70.0);
    assert_eq!(mask.keep_clear, MapLength::metres(40.0));
    assert_eq!(
        mask.edits.iter().map(|edit| edit.operation).collect::<Vec<_>>(),
        [MaskEditOperation::AddToWhiteRange, MaskEditOperation::RemoveFromWhiteRange, MaskEditOperation::AddWhite, MaskEditOperation::RemoveWhite]
    );
    assert_eq!(mask.edits[1].shape, MaskShape::Circle { center: MapPoint::new(50.0, -20.0), radius: 4.0 });
    assert_eq!(event.control(&ControlID::new("c2")).unwrap().position, MapPoint::new(50.0, -40.0));
    assert_eq!(bends(&event, &ControlID::new("c3"), &ControlID::new("c4"), &course.id), vec![MapPoint::new(80.0, -20.0)]);
}

#[test]
fn north_line_symbols_apply_to_every_underlay() {
    let mut base = base_event();
    base.underlays = vec![
        Underlay::new(UnderlayID::new("a"), UnderlayKind::Image, "a.png"),
        Underlay::new(UnderlayID::new("b"), UnderlayKind::Image, "b.png"),
    ];
    let chosen = apply("north-line-symbols 601.0 601.1", &base, &mut ids).unwrap();
    let both = NorthLineSymbols::Chosen(vec!["601.0".to_string(), "601.1".to_string()]);
    assert_eq!(chosen.underlays.iter().map(|underlay| underlay.north_line_symbols.clone()).collect::<Vec<_>>(), [both.clone(), both]);
    let none = apply("north-line-symbols none", &base, &mut ids).unwrap();
    assert_eq!(none.underlays.iter().map(|underlay| underlay.north_line_symbols.clone()).collect::<Vec<_>>(), [NorthLineSymbols::None, NorthLineSymbols::None]);
}

#[test]
fn mistakes_name_their_line() {
    let cases = [
        ("course W like T = 31 99", 1, "no control with code 99"),
        ("course W like T = 31 32\nsection W 1 7 window", 2, "positions run from 1 to 2"),
        ("course W like T = 31 32\n\nsection W 1 2 window R=0", 3, "nonPositiveLength"),
        ("course W like T = 31 32\nopacity W 120", 2, "opacityOutOfRange"),
        ("course W like T = 31 32\nedit W add-white circle 1,2", 2, "missing radius"),
        ("course W like T = 31 32\nedit W paint circle 1,2 3", 2, "operation is one of"),
        ("course W like T = 31 32\nsection W 2 1 window", 2, "invalidSection"),
        ("frobnicate", 1, "unknown statement frobnicate"),
    ];
    for (text, line, message) in cases {
        let error = failure(text);
        assert_eq!(error.line, line, "{text}");
        assert!(error.message.contains(message), "{text}: {}", error.message);
    }
}

#[test]
fn errors_from_editing_read_like_swifts_interpolation_and_the_operations_are_sorted() {
    assert_eq!(
        failure("course W like T = 31 32\nsection W 1 2 window R=0").message,
        "nonPositiveLength(MapLength(value: 0.0, unit: groundMetres))"
    );
    assert_eq!(failure("course W like T = 31 32\nopacity W 120").message, "opacityOutOfRange(120.0)");
    assert_eq!(
        failure("course W like T = 31 32\nedit W paint circle 1,2 3").message,
        "operation is one of add-range, add-white, remove-range, remove-white, got paint"
    );
    assert_eq!(failure("frobnicate").to_string(), "line 1: unknown statement frobnicate");
    assert!(!failure("course W like T = 31 32\nsection W 2 1 window").message.contains("InvalidSection"));
}

#[test]
fn a_crlf_ending_counts_as_two_lines_and_other_unicode_newlines_split_lines_too() {
    assert_eq!(failure("course W like T = 31 32\r\nopacity W 120").line, 3);
    assert_eq!(failure("course W like T = 31 32\u{2028}opacity W 120").line, 2);
    assert_eq!(failure("course W like T = 31 32\u{0085}\u{2029}opacity W 120").line, 3);
}

#[test]
fn a_tab_does_not_separate_words_and_full_width_spaces_around_a_line_are_trimmed() {
    assert_eq!(failure("opacity\tT 50").message, "unknown statement opacity\tT");
    let event = run("\u{3000}opacity T 50\u{3000}# comment").unwrap();
    assert_eq!(course_named(&event, "T").mask.as_ref().unwrap().white_opacity_percent, 50.0);
}

#[test]
fn splitting_drops_empty_parts_and_non_numbers_like_swift() {
    let event = run("course W like T = 31 32\nsection W 1 2 window R==60").unwrap();
    assert_eq!(course_named(&event, "W").mask.as_ref().unwrap().sections[0].radius, MapLength::metres(60.0));
    let event = run("course W like T = 31 32\nedit W add-white circle 1,x,2 3").unwrap();
    assert_eq!(course_named(&event, "W").mask.as_ref().unwrap().edits[0].shape, MaskShape::Circle { center: MapPoint::new(1.0, 2.0), radius: 3.0 });
    let event = run("course W like T = 31 32\nedit W add-white circle 33::1,2 3").unwrap();
    assert_eq!(course_named(&event, "W").mask.as_ref().unwrap().edits[0].shape, MaskShape::Circle { center: MapPoint::new(51.0, -28.0), radius: 3.0 });
}

#[test]
fn a_point_swift_would_read_past_its_parts_is_a_mistake_on_its_line() {
    let error = failure("course W like T = 31 32\nedit W add-white circle :1,2 3");
    assert_eq!((error.line, error.message.as_str()), (2, "expected x,y or CODE:dx,dy, got :1,2"));
    assert_eq!(failure("course W like T = 31 32\nedit W add-white circle 33: 3").message, "expected x,y or CODE:dx,dy, got 33:");
}

#[test]
fn numbers_are_read_as_swift_reads_doubles_including_hexadecimal() {
    let event = run("opacity T 0x1p3").unwrap();
    assert_eq!(course_named(&event, "T").mask.as_ref().unwrap().white_opacity_percent, 8.0);
    let event = run("opacity T 0x1.8p1\nkeep-clear T +5").unwrap();
    let mask = course_named(&event, "T").mask.clone().unwrap();
    assert_eq!((mask.white_opacity_percent, mask.keep_clear), (3.0, MapLength::metres(5.0)));
    assert_eq!(failure("opacity T 0xg").message, "opacity is not a number: 0xg");
    assert_eq!(failure("opacity T nan").message, "opacityOutOfRange(nan)");
}

#[test]
fn positions_that_are_not_finite_or_too_large_are_mistakes_and_fractions_are_cut_toward_zero() {
    assert_eq!(failure("course W like T = 31 32\nsection W inf 2 window").message, "first position is out of range: inf");
    assert_eq!(failure("course W like T = 31 32\nsection W 1 1e300 window").message, "last position is out of range: 1e+300");
    assert_eq!(failure("scale T nan").message, "scale is out of range: nan");
    let event = run("course W like T = 31 32 33\nsection W 1 2.5 window").unwrap();
    let course = course_named(&event, "W");
    assert_eq!(course.mask.as_ref().unwrap().sections[0].last, course.course_controls()[1].id);
}

#[test]
fn section_positions_count_only_the_controls_of_the_course() {
    let mut base = base_event();
    let mut forked = Course::new(CourseID::new("f"), "F", 10000);
    forked.elements = vec![
        CourseElement::Control(CourseControl::new(CourseControlID::new("f0"), ControlID::new("c0"))),
        CourseElement::Fork(ForkID::new("fork")),
        CourseElement::Control(CourseControl::new(CourseControlID::new("f1"), ControlID::new("c1"))),
        CourseElement::Control(CourseControl::new(CourseControlID::new("f2"), ControlID::new("c2"))),
    ];
    base.courses.push(forked);
    let event = apply("section F 2 3 window", &base, &mut ids).unwrap();
    let section = &course_named(&event, "F").mask.as_ref().unwrap().sections[0];
    assert_eq!((section.first.raw_value(), section.last.raw_value()), ("f1", "f2"));
    assert_eq!(apply("section F 1 4 window", &base, &mut ids).unwrap_err().message, "positions run from 1 to 3");
}

#[test]
fn course_names_and_control_codes_match_under_canonical_equivalence() {
    let mut base = base_event();
    base.courses[0].name = "Caf\u{e9}".to_string();
    base.controls[0].code = "\u{e9}1".to_string();
    let event = apply("course W like Cafe\u{301} = e\u{301}1 32\nopacity Cafe\u{301} 30", &base, &mut ids).unwrap();
    assert_eq!(course_named(&event, "Caf\u{e9}").mask.as_ref().unwrap().white_opacity_percent, 30.0);
    assert_eq!(course_named(&event, "W").course_controls()[0].control_id, ControlID::new("c0"));
    assert_eq!(apply("opacity Cafe 30", &base, &mut ids).unwrap_err().message, "no course named Cafe");
}
