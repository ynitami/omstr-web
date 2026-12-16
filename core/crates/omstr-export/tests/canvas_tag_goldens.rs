#[path = "canvas_support/mod.rs"]
mod canvas_support;

use std::path::PathBuf;

use canvas_support::{counting_ids, japanese_fonts};
use omstr_edit::document_state::DocumentState;
use omstr_edit::map_press::MapWindowHit;
use omstr_edit::press_rules::Stage;
use omstr_export::canvas_tags::{map_window_tags, split_tags, BundledTagFont, RecordedTagSizes, TagTextMeasure, TextSize, TAG_PADDING_WIDTH_POINTS};
use omstr_export::notice_tag_placement::NoticeTagPlacement;
use omstr_edit::sheet_notices::{sheet_notices, SheetNoticeContext};
use omstr_export::paper_notice_tags::{paper_notice_tags, PaperCanvas, SelectedWindowMarks};
use omstr_model::sheet_title::TitleMeasures;
use omstr_model::event::CourseID;
use omstr_model::project_format::ProjectFormat;
use omstr_model::sheet::{SheetID, SheetWindowID};
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_path::Rect;
use serde_json::Value;

fn scenes_folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/canvas-scenes")
}

fn recorded(name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(scenes_folder().join(format!("{name}.json"))).expect("the recorded tags")).expect("JSON")
}

fn opened(name: &str, stage: Stage) -> DocumentState {
    let mut event = ProjectFormat::decode(&std::fs::read(scenes_folder().join(name).join("project.json")).expect("project.json")).expect("a project");
    canvas_support_halve(&mut event);
    let mut state = DocumentState::new(event, counting_ids());
    state.set_course_id(Some(CourseID::new("A")));
    state.enter(stage);
    state
}

fn canvas_support_halve(event: &mut omstr_model::event::Event) {
    for section in event.courses.iter_mut().filter_map(|course| course.mask.as_mut()).flat_map(|mask| mask.sections.iter_mut()) {
        if section.style == omstr_model::course_mask::MaskStyle::Window {
            section.radius.value /= 2.0;
        }
    }
}

fn swift_sizes(record: &Value) -> RecordedTagSizes {
    RecordedTagSizes(
        record["textSizes"]
            .as_array()
            .expect("text sizes")
            .iter()
            .map(|size| (size["text"].as_str().unwrap().to_string(), TextSize { width: size["width"].as_f64().unwrap(), height: size["height"].as_f64().unwrap() }))
            .collect(),
    )
}

struct SwiftThenBundled<'a> {
    swift: &'a RecordedTagSizes,
    bundled: &'a BundledTagFont<'a>,
}

impl TagTextMeasure for SwiftThenBundled<'_> {
    fn measure(&self, text: &str) -> Result<TextSize, omstr_export::canvas_tags::MissingGlyphs> {
        self.swift.measure(text).or_else(|_| self.bundled.measure(text))
    }
}

fn rect_of(value: &Value) -> Rect {
    let numbers: Vec<f64> = value.as_array().expect("a rect").iter().map(|number| number.as_f64().unwrap()).collect();
    Rect::new(numbers[0], numbers[1], numbers[2], numbers[3])
}

fn same_rect(a: &Rect, b: &Rect) -> bool {
    [(a.x, b.x), (a.y, b.y), (a.width, b.width), (a.height, b.height)].iter().all(|(p, q)| (p - q).abs() < 1e-9)
}

fn width_share_limit() -> f64 {
    let source = std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../web/tests/support/canvasTolerances.ts")).expect("the tolerance file");
    let line = source.lines().find(|line| line.starts_with("export const TAG_WIDTH_SHARE_LIMIT")).expect("the tag width share");
    line.split('=').nth(1).unwrap().trim().trim_end_matches(';').parse().expect("a number")
}

fn tag_text_width(measure: &dyn TagTextMeasure, text: &str) -> f64 {
    measure.measure(text).expect("glyphs").width
}

fn map_window_cases(record: &Value) -> Vec<(bool, f64, Vec<Value>)> {
    ["unselected", "selected"]
        .iter()
        .flat_map(|key| record[*key].as_array().expect("cases").iter().map(move |case| (*key == "selected", case["pointsPerMm"].as_f64().unwrap(), case["tags"].as_array().unwrap().clone())))
        .collect()
}

fn select(state: &mut DocumentState, record: &Value) {
    let window = SheetWindowID::new(record["selectedWindow"].as_str().expect("a selected window"));
    let sheet = state.shown_map_windows().into_iter().find(|mark| mark.window == window).expect("the selected window on the map").sheet;
    state.select_window_on_map(&MapWindowHit::new(sheet, window), None);
}

#[test]
fn map_window_tags_with_swifts_text_sizes_for_the_shown_texts_match_swift() {
    let record = recorded("tags-map-windows");
    let swift = swift_sizes(&record);
    let fonts = japanese_fonts();
    let bundled = BundledTagFont(&fonts);
    let sizes = SwiftThenBundled { swift: &swift, bundled: &bundled };
    let mut compared = 0;
    for (selected, points_per_mm, swift) in map_window_cases(&record) {
        let mut state = opened("tags-map-windows", Stage::Output);
        if selected {
            select(&mut state, &record);
        }
        let tags = map_window_tags(&state, &sizes, points_per_mm).expect("recorded sizes");
        assert_eq!(tags.iter().map(|tag| tag.text.clone()).collect::<Vec<_>>(), swift.iter().map(|tag| tag["text"].as_str().unwrap().to_string()).collect::<Vec<_>>(), "{points_per_mm} {selected}");
        for (tag, want) in tags.iter().zip(&swift) {
            assert!(same_rect(&tag.rect, &rect_of(&want["rect"])), "{points_per_mm} {selected} {:?} {want}", tag.rect);
            assert_eq!(tag.selected, want["selected"].as_bool().unwrap());
            compared += 1;
        }
    }
    assert!(compared >= 6, "{compared}");
}

#[test]
fn map_window_tags_measured_with_the_bundled_fonts_keep_swifts_texts_within_the_width_share() {
    let record = recorded("tags-map-windows");
    let fonts = japanese_fonts();
    let measure = BundledTagFont(&fonts);
    let sizes = swift_sizes(&record);
    let limit = width_share_limit();
    let mut compared = 0;
    for (selected, points_per_mm, swift) in map_window_cases(&record) {
        let mut state = opened("tags-map-windows", Stage::Output);
        if selected {
            select(&mut state, &record);
        }
        let tags = map_window_tags(&state, &measure, points_per_mm).expect("bundled glyphs");
        assert_eq!(tags.iter().map(|tag| tag.text.clone()).collect::<Vec<_>>(), swift.iter().map(|tag| tag["text"].as_str().unwrap().to_string()).collect::<Vec<_>>());
        for (tag, want) in tags.iter().zip(&swift) {
            let swift_rect = rect_of(&want["rect"]);
            let ours = tag_text_width(&measure, &tag.text);
            let theirs = tag_text_width(&sizes, &tag.text);
            assert!((ours - theirs).abs() <= limit * theirs, "{} {ours} {theirs}", tag.text);
            assert!(((tag.rect.width - swift_rect.width) * points_per_mm - (ours - theirs)).abs() < 1e-9, "{} {:?} {swift_rect:?}", tag.text, tag.rect);
            assert!((tag.rect.x - swift_rect.x).abs() < 1e-9, "{} {:?} {swift_rect:?}", tag.text, tag.rect);
            println!("{points_per_mm} {selected} {}: bundled {ours:.2} Swift {theirs:.2}", tag.text);
            compared += 1;
        }
    }
    assert!(compared >= 6, "{compared}");
}

#[test]
fn split_tags_with_swifts_text_sizes_match_swift_and_the_bundled_fonts_stay_within_the_width_share() {
    let record = recorded("tags-splits");
    let sizes = swift_sizes(&record);
    let fonts = japanese_fonts();
    let measure = BundledTagFont(&fonts);
    let limit = width_share_limit();
    let mut compared = 0;
    for case in record["byPointsPerMm"].as_array().expect("cases") {
        let points_per_mm = case["pointsPerMm"].as_f64().unwrap();
        let swift = case["tags"].as_array().unwrap();
        let state = opened("tags-splits", Stage::Course);
        let recorded_tags = split_tags(&state, &sizes, points_per_mm).expect("recorded sizes");
        let bundled_tags = split_tags(&state, &measure, points_per_mm).expect("bundled glyphs");
        assert_eq!(recorded_tags.len(), swift.len());
        assert_eq!(bundled_tags.len(), swift.len());
        for ((tag, bundled), want) in recorded_tags.iter().zip(&bundled_tags).zip(swift) {
            assert_eq!(tag.text, want["text"].as_str().unwrap());
            assert_eq!(bundled.text, tag.text);
            assert_eq!(tag.number, want["number"].as_u64().unwrap() as usize);
            assert!(same_rect(&tag.rect, &rect_of(&want["rect"])), "{points_per_mm} {:?} {want}", tag.rect);
            let ours = tag_text_width(&measure, &tag.text);
            let theirs = tag_text_width(&sizes, &tag.text);
            assert!((ours - theirs).abs() <= limit * theirs, "{} {ours} {theirs}", tag.text);
            println!("{points_per_mm} {}: bundled {ours:.2} Swift {theirs:.2}", tag.text);
            compared += 1;
        }
    }
    assert!(compared >= 4, "{compared}");
}

struct PlacedNoticeTag {
    points_per_mm: f64,
    placement: NoticeTagPlacement,
    rect: Rect,
    right_top: Rect,
    marks: Vec<Rect>,
    others: Vec<Rect>,
}

fn paper_notice_tags_land_where_swift_put_them(scene: &str) -> Vec<PlacedNoticeTag> {
    let record = recorded(scene);
    let sizes = swift_sizes(&record);
    let mut state = opened(scene, Stage::Output);
    let sheet_id = SheetID::new(record["sheet"].as_str().expect("a sheet"));
    state.show_paper(&sheet_id, None);
    let sheet = state.open_sheet().expect("the open sheet").clone();
    let layouts = state.event().window_layouts(&sheet, CourseSymbolCatalog::isom2017_2());
    let mut placed = Vec::new();
    for case in record["byPointsPerMm"].as_array().expect("cases") {
        let points_per_mm = case["pointsPerMm"].as_f64().unwrap();
        let canvas = PaperCanvas::new(&sheet, points_per_mm);
        let badges: Vec<Rect> = layouts.iter().map(|layout| canvas.rect(&layout.badge_outline(sheet.draws_cut_lines).bounds())).collect();
        let swift_badges: Vec<Rect> = case["badges"].as_array().unwrap().iter().map(rect_of).collect();
        assert_eq!(badges.len(), swift_badges.len());
        for (ours, theirs) in badges.iter().zip(&swift_badges) {
            assert!(same_rect(ours, theirs), "{points_per_mm} {ours:?} {theirs:?}");
        }
        let title: Vec<Rect> = case["title"].as_array().unwrap().iter().map(rect_of).collect();
        for tag in case["tags"].as_array().unwrap() {
            let number = tag["number"].as_u64().unwrap() as usize;
            let layout = layouts.iter().find(|layout| layout.number == number).expect("the window of the tag");
            let window = canvas.rect(&layout.outline().bounds());
            assert!(same_rect(&window, &rect_of(&tag["windowRect"])), "{points_per_mm} {window:?}");
            let marks = SelectedWindowMarks::of(layout, &sheet, &canvas).rects(&sizes).expect("recorded sizes");
            let swift_marks: Vec<Rect> = tag["marks"]["rects"].as_array().unwrap().iter().map(rect_of).collect();
            assert_eq!(marks.len(), swift_marks.len());
            for (ours, theirs) in marks.iter().zip(&swift_marks) {
                assert!(same_rect(ours, theirs), "{points_per_mm} {number} {ours:?} {theirs:?}");
            }
            let size = sizes.measure(tag["text"].as_str().unwrap()).expect("a recorded size");
            let (width, height) = (size.width + TAG_PADDING_WIDTH_POINTS, size.height + 2.0);
            let obstacles: Vec<Rect> = title.iter().chain(&badges).chain(&marks).copied().collect();
            let placement = NoticeTagPlacement::choose(&window, width, height, &obstacles);
            let expected = match tag["placement"].as_str().unwrap() {
                "rightTop" => NoticeTagPlacement::RightTop,
                "leftTop" => NoticeTagPlacement::LeftTop,
                "below" => NoticeTagPlacement::Below,
                other => panic!("{other}"),
            };
            assert_eq!(placement, expected, "{points_per_mm} {number}");
            assert!(same_rect(&placement.rect(&window, width, height), &rect_of(&tag["rect"])), "{points_per_mm} {number}");
            placed.push(PlacedNoticeTag {
                points_per_mm,
                placement: expected,
                rect: placement.rect(&window, width, height),
                right_top: NoticeTagPlacement::RightTop.rect(&window, width, height),
                marks: marks.clone(),
                others: title.iter().chain(&badges).copied().collect(),
            });
        }
        let fonts = japanese_fonts();
        let context = SheetNoticeContext { library: &fonts, measures: &TitleMeasures::BUNDLED, catalog: CourseSymbolCatalog::isom2017_2() };
        let notices = sheet_notices(state.event(), None, &context);
        let ours = paper_notice_tags(&state, &notices, &fonts, &TitleMeasures::BUNDLED, &sizes, points_per_mm).expect("recorded sizes");
        let swift: Vec<&Value> = case["tags"].as_array().unwrap().iter().collect();
        assert_eq!(ours.len(), swift.len(), "{points_per_mm}");
        for (tag, want) in ours.iter().zip(swift) {
            assert_eq!(tag.text, want["text"].as_str().unwrap());
            assert!(same_rect(&tag.rect, &rect_of(&want["rect"])), "{points_per_mm} {} {:?} {:?}", tag.text, tag.placement, want["placement"]);
        }
    }
    placed
}

#[test]
fn paper_notice_tags_with_swifts_text_sizes_land_where_swift_put_them() {
    let placed = paper_notice_tags_land_where_swift_put_them("tags-paper-notices");
    assert!(placed.len() >= 8, "{}", placed.len());
}

#[test]
fn a_notice_tag_whose_right_top_only_its_own_marks_block_lands_where_swift_put_it() {
    let placed = paper_notice_tags_land_where_swift_put_them("tags-paper-own-marks");
    let blocked: Vec<&PlacedNoticeTag> = placed.iter().filter(|tag| tag.placement != NoticeTagPlacement::RightTop).collect();
    assert_eq!(blocked.iter().map(|tag| tag.points_per_mm).collect::<Vec<_>>(), vec![0.5, 1.0]);
    for tag in blocked {
        assert_eq!(tag.placement, NoticeTagPlacement::LeftTop, "{}", tag.points_per_mm);
        assert!(tag.marks.iter().any(|mark| mark.intersects(&tag.right_top)), "{}", tag.points_per_mm);
        assert!(tag.others.iter().all(|other| !other.intersects(&tag.right_top)), "{}", tag.points_per_mm);
        assert!(tag.marks.iter().chain(&tag.others).all(|obstacle| !obstacle.intersects(&tag.rect)), "{}", tag.points_per_mm);
    }
}
