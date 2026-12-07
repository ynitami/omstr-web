mod support;

use omstr_edit::fork_editing::{insert_fork, ElementContainer, ElementLocation};
use omstr_edit::sheet_editing::{layout_of, minimum_manual_size, clamped_map_center, SheetContext};
use omstr_edit::sheet_notices::{sheet_notices_for, SheetNoticeKind};
use omstr_edit::sheet_specification::{SheetSpecification, SheetSpecificationError};
use omstr_edit::split_specification::SplitSpecification;
use omstr_model::course_splits::{CourseSplit, SplitNumbering, SplitRangeReference, SplitStartMark};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::{EntityID, MapPoint, MapRect};
use omstr_model::sheet::{ManualWindowFrame, PaperOrientation, PaperPoint, PaperSize, PrintSheet, SheetPaper, WindowShape};
use omstr_model::sheet_title::TitleMeasures;
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_text::FontLibrary;
use support::ids;

fn with_context<T>(body: impl FnOnce(&SheetContext) -> T) -> T {
    let library = FontLibrary::latin_only();
    let measures = TitleMeasures::BUNDLED;
    body(&SheetContext { library: &library, measures: &measures, catalog: CourseSymbolCatalog::isom2017_2() })
}

fn course_with(id: &str, name: &str, spots: &[(&str, ControlKind, f64, f64)]) -> (Vec<Control>, Course) {
    let controls = spots.iter().map(|(code, kind, x, y)| Control::new(ControlID::new(*code), *code, *kind, MapPoint::new(*x, *y))).collect();
    let mut course = Course::new(CourseID::new(id), name, 10000);
    course.elements =
        spots.iter().map(|(code, ..)| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("c-{code}")), ControlID::new(*code)))).collect();
    course.print_area = Some(MapRect { min_x: 0.0, min_y: -70.0, max_x: 70.0, max_y: 0.0 });
    (controls, course)
}

fn sheet_event() -> Event {
    let mut event = Event::new("Spec", 10000);
    let (controls, course) = course_with(
        "spec",
        "回す",
        &[("s", ControlKind::Start, 10.0, -12.0), ("41", ControlKind::Control, 31.0, -9.0), ("42", ControlKind::Control, 47.0, -26.0), ("f", ControlKind::Finish, 6.0, -55.0)],
    );
    event.controls = controls;
    event.courses = vec![course];
    event.sheets = vec![PrintSheet::new(EntityID::from_random_bytes(ids()), "古い")];
    event
}

fn split_event() -> Event {
    let mut event = Event::new("Spec", 10000);
    let (controls, course) = course_with(
        "spec",
        "分ける",
        &[
            ("s", ControlKind::Start, 10.0, -12.0),
            ("41", ControlKind::Control, 31.0, -9.0),
            ("m", ControlKind::MapExchange, 47.0, -26.0),
            ("42", ControlKind::Control, 30.0, -40.0),
            ("f", ControlKind::Finish, 6.0, -55.0),
        ],
    );
    event.controls = controls;
    event.courses = vec![course];
    event
}

fn apply_sheets(json: &str, event: &mut Event) -> Result<(), SheetSpecificationError> {
    let specifications = SheetSpecification::decode(json.as_bytes()).unwrap();
    with_context(|context| SheetSpecification::apply(&specifications, event, context, &mut ids))
}

fn sheets(json: &str) -> Result<Event, SheetSpecificationError> {
    let mut event = sheet_event();
    apply_sheets(json, &mut event).map(|_| event)
}

fn splits(json: &str, event: &Event) -> Result<Event, String> {
    let mut event = event.clone();
    let specifications = SplitSpecification::decode(json.as_bytes()).unwrap();
    SplitSpecification::apply(&specifications, &mut event).map(|_| event).map_err(|error| error.to_string())
}

#[test]
fn the_sheets_of_the_specification_replace_the_projects_sheets_in_their_order() {
    let event = sheets(
        r#"[{"name": "B", "windows": []},
         {"name": "A", "paper": {"size": "a3", "orientation": "portrait"}, "title": false, "cutLines": true, "titleAt": {"x": 20, "y": 30},
          "windows": [{"course": "回す", "shape": "rectangle", "at": {"x": 100, "y": 150}, "rotation": 375}]}]"#,
    )
    .unwrap();
    assert_eq!(event.sheets.iter().map(|sheet| sheet.name.as_str()).collect::<Vec<_>>(), vec!["B", "A"]);
    let a = &event.sheets[1];
    assert_eq!(a.paper, SheetPaper { size: PaperSize::A3, orientation: PaperOrientation::Portrait });
    assert!(!a.draws_title);
    assert!(a.draws_cut_lines);
    assert_eq!(a.title_position, Some(PaperPoint::new(20.0, 30.0)));
    assert_eq!(a.windows.iter().map(|window| window.shape).collect::<Vec<_>>(), vec![WindowShape::Rectangle]);
    assert_eq!(a.windows.iter().map(|window| window.paper_center).collect::<Vec<_>>(), vec![PaperPoint::new(100.0, 150.0)]);
    assert_eq!(a.windows.iter().map(|window| window.rotation_degrees).collect::<Vec<_>>(), vec![15.0]);
    assert_eq!(a.windows.iter().map(|window| window.manual_frame).collect::<Vec<_>>(), vec![None]);
    assert_eq!(event.sheets[0].paper, SheetPaper::A4_LANDSCAPE);
    assert!(event.sheets[0].draws_title);
    assert!(!event.sheets[0].draws_cut_lines);
}

#[test]
fn a_manual_window_goes_through_the_same_minimum_and_centre_limits_as_the_app() {
    let event = sheets(
        r#"[{"name": "S", "windows": [{"course": "回す", "manual": {"mapCenter": {"x": 30, "y": -30}, "width": 200, "height": 200}},
                                   {"course": "回す", "manual": {"mapCenter": {"x": 30, "y": -30}, "width": 1, "height": 1}}]}]"#,
    )
    .unwrap();
    let sheet = &event.sheets[0];
    let (wide, narrow) = (&sheet.windows[0], &sheet.windows[1]);
    assert_eq!(wide.manual_frame, Some(ManualWindowFrame { map_center: MapPoint::new(30.0, -30.0), width: 200.0, height: 200.0 }));
    let (minimum, clamped) = with_context(|context| {
        let layout = layout_of(&event, &narrow.id, &sheet.id, context).unwrap();
        (minimum_manual_size(&layout), clamped_map_center(&layout, MapPoint::new(30.0, -30.0)))
    });
    assert_eq!(narrow.manual_frame.map(|frame| frame.width), Some(minimum.width));
    assert_eq!(narrow.manual_frame.map(|frame| frame.map_center), Some(clamped));
}

#[test]
fn windows_without_a_position_are_laid_out_without_overlapping() {
    let event = sheets(r#"[{"name": "S", "windows": [{"course": "回す", "rotation": 90}, {"course": "回す", "rotation": 180}]}]"#).unwrap();
    let sheet = &event.sheets[0];
    assert_eq!(sheet.windows.len(), 2);
    let found = with_context(|context| sheet_notices_for(&event, sheet, None, context));
    assert_eq!(found.iter().filter(|notice| notice.kind == SheetNoticeKind::Overlap).count(), 0);
    assert_ne!(sheet.windows[0].paper_center, sheet.windows[1].paper_center);
}

#[test]
fn an_unknown_course_or_a_clashing_name_names_the_sheet_and_window() {
    assert_eq!(sheets(r#"[{"name": "S", "windows": [{"course": "無い"}]}]"#).unwrap_err().to_string(), "sheet 1 window 1: unknown course 無い");
    let clash = sheets(r#"[{"name": "S", "windows": []}, {"name": "s", "windows": []}]"#).unwrap_err();
    assert_eq!(clash.sheet, 2);
    assert_eq!(clash.to_string(), "sheet 2: 「S」と同じ名前のファイルになるシートがあります");
}

#[test]
fn a_failed_sheet_specification_leaves_the_project_as_it_was() {
    let mut event = sheet_event();
    let before = event.clone();
    assert!(apply_sheets(r#"[{"name": "A", "windows": []}, {"name": " ", "windows": []}]"#, &mut event).is_err());
    assert_eq!(event, before);
}

#[test]
fn sheet_specifications_skip_unknown_keys_find_courses_under_canonical_equivalence_and_refuse_fractional_ranges() {
    let mut event = sheet_event();
    event.courses[0].name = "Caf\u{E9}".to_string();
    apply_sheets(r#"[{"name": "S", "colour": "red", "windows": [{"course": "Café", "at": {"x": 100, "y": 100}, "note": 1}]}]"#, &mut event).unwrap();
    assert_eq!(event.sheets[0].windows.len(), 1);
    assert!(SheetSpecification::decode(br#"[{"name": "S", "windows": [{"course": "A", "range": 2.0}]}]"#).is_err());
    assert!(SheetSpecification::decode(br#"[{"name": "S", "windows": [{"course": "A", "range": 2}]}]"#).is_ok());
    assert!(SheetSpecification::decode(br#"[{"windows": []}]"#).is_err());
}

#[test]
fn splits_go_in_through_the_editing_rules_with_their_defaults() {
    let event =
        splits(r#"{"分ける": [{"at": 2}, {"at": 3}, {"at": 4, "startMark": "mapExchange", "numbering": "restarting"}]}"#, &split_event()).unwrap();
    let course = event.course(&CourseID::new("spec")).unwrap();
    assert_eq!(course.split_controls().iter().map(|control| control.id.raw_value()).collect::<Vec<_>>(), vec!["c-41", "c-m", "c-42"]);
    assert_eq!(
        course.split_controls().iter().filter_map(|control| control.split).collect::<Vec<_>>(),
        vec![
            CourseSplit { start_mark: SplitStartMark::Start, numbering: SplitNumbering::Continuing },
            CourseSplit { start_mark: SplitStartMark::MapExchange, numbering: SplitNumbering::Continuing },
            CourseSplit { start_mark: SplitStartMark::MapExchange, numbering: SplitNumbering::Restarting },
        ]
    );
    assert_eq!(course.split_ranges().iter().map(|range| range.bounds.clone()).collect::<Vec<_>>(), vec![0..=1, 1..=2, 2..=3, 3..=4]);
}

#[test]
fn a_refused_split_stops_with_its_course_element_and_reason_and_changes_nothing() {
    let event = split_event();
    let cases = [
        (r#"{"分ける": [{"at": 1}]}"#, "分ける: element 1: 前にスタートかコントロールを足すと、ここで分けられます"),
        (r#"{"分ける": [{"at": 2}, {"at": 5}]}"#, "分ける: element 5: 後ろにコントロールかゴールを足すと、ここで分けられます"),
        (r#"{"分ける": [{"at": 9}]}"#, "分ける: no control at element 9"),
        (r#"{"ない": [{"at": 2}]}"#, "ない: unknown course"),
    ];
    for (json, message) in cases {
        assert_eq!(splits(json, &event), Err(message.to_string()), "{json}");
    }
    let mut kept = event.clone();
    let specifications = SplitSpecification::decode(r#"{"分ける": [{"at": 2}, {"at": 5}]}"#.as_bytes()).unwrap();
    assert!(SplitSpecification::apply(&specifications, &mut kept).is_err());
    assert_eq!(kept, event);
}

#[test]
fn a_window_of_the_sheet_specification_names_its_split_range_by_number() {
    let mut event = splits(r#"{"分ける": [{"at": 3}]}"#, &split_event()).unwrap();
    apply_sheets(r#"[{"name": "練習", "windows": [{"course": "分ける", "range": 1}, {"course": "分ける", "range": 2}, {"course": "分ける"}]}]"#, &mut event).unwrap();
    assert_eq!(
        event.sheets[0].windows.iter().map(|window| window.range.clone()).collect::<Vec<_>>(),
        vec![Some(SplitRangeReference::FIRST), Some(SplitRangeReference { after: Some(CourseControlID::new("c-m")) }), None]
    );
    let error = apply_sheets(r#"[{"name": "練習", "windows": [{"course": "分ける", "range": 3}]}]"#, &mut event).unwrap_err();
    assert!(error.to_string().contains("course 分ける has no split range 3"), "{error}");
}

#[test]
fn a_missing_split_range_names_the_sheet_by_its_own_number_not_the_range_number() {
    let mut event = splits(r#"{"分ける": [{"at": 3}]}"#, &split_event()).unwrap();
    let error = apply_sheets(r#"[{"name": "一", "windows": []}, {"name": "二", "windows": [{"course": "分ける"}, {"course": "分ける", "range": 7}]}]"#, &mut event)
        .unwrap_err();
    assert_eq!(error, SheetSpecificationError { sheet: 2, window: Some(2), message: "course 分ける has no split range 7".to_string() });
    assert_eq!(error.to_string(), "sheet 2 window 2: course 分ける has no split range 7");
}

#[test]
fn split_specifications_go_through_the_course_names_in_canonical_order() {
    let mut event = split_event();
    let (controls, mut second) = course_with("other", "B", &[("s2", ControlKind::Start, 0.0, 0.0), ("f2", ControlKind::Finish, 5.0, 5.0)]);
    event.controls.extend(controls);
    second.name = "B".to_string();
    event.courses.push(second);
    assert_eq!(splits(r#"{"分ける": [{"at": 1}], "B": [{"at": 1}]}"#, &event), Err("B: element 1: 前にスタートかコントロールを足すと、ここで分けられます".to_string()));
    assert_eq!(splits(r#"{"Zz": [{"at": 1}], "Café": [{"at": 1}], "Caféx": [{"at": 1}]}"#, &event), Err("Caf\u{E9}: unknown course".to_string()));
    assert_eq!(splits(r#"{"Caféx": [{"at": 1}], "Zz": [{"at": 1}]}"#, &event), Err("Cafe\u{301}x: unknown course".to_string()));
}

#[test]
fn split_specifications_find_courses_under_canonical_equivalence_and_count_elements_with_forks() {
    let mut event = split_event();
    event.courses[0].name = "Caf\u{E9}".to_string();
    let found = splits(r#"{"Café": [{"at": 2}]}"#, &event).unwrap();
    assert_eq!(found.courses[0].split_controls().len(), 1);
    assert_eq!(splits(r#"{"Café": [{"at": 0}]}"#, &event), Err("Café: no control at element 0".to_string()));
    assert_eq!(splits(r#"{"Café": [{"at": -3}]}"#, &event), Err("Café: no control at element -3".to_string()));

    let mut forked = split_event();
    insert_fork(&mut forked, &ElementLocation::new(ElementContainer::Course(CourseID::new("spec")), 2), 2, &mut ids).unwrap();
    assert!(matches!(forked.courses[0].elements[2], CourseElement::Fork(_)));
    assert_eq!(splits(r#"{"分ける": [{"at": 3}]}"#, &forked), Err("分ける: no control at element 3".to_string()));
    assert_eq!(splits(r#"{"分ける": [{"at": 2}]}"#, &forked), Err("分ける: element 2: 分岐のあるコースは分けられません".to_string()));
    assert!(SplitSpecification::decode(br#"{"A": [{"at": 2.0}]}"#).is_err());
}
