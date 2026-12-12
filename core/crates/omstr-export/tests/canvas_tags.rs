#[path = "canvas_support/mod.rs"]
mod canvas_support;

use canvas_support::{map_window_canvas, mid, point, split_canvas, with_sheet_context};
use omstr_edit::document_state::map_windows::map_point;
use omstr_edit::map_press::{MapCard, MapWindowHit};
use omstr_edit::picking::Selection;
use omstr_edit::press_rules::{PressTarget, Stage};
use omstr_edit::tool::Tool;
use omstr_export::canvas_tags::{
    away_from_number, number_list, overlapping_clusters, stacked, tag_size, BundledTagFont, MapWindowTag, MissingGlyphs, RecordedTagSizes, TagTextMeasure, TextSize,
};
use omstr_export::core_graphics_rect::{contains, intersects};
use omstr_model::event::{ControlID, CourseControlID, CourseID};
use omstr_model::sheet::{SheetID, SheetWindowID};
use omstr_model::sheet_layout::WindowSizing;
use omstr_path::{Point, Rect};
use omstr_text::FontLibrary;

fn on_line(canvas: &canvas_support::Canvas) -> omstr_model::primitives::MapPoint {
    let mark = canvas.model.shown_map_windows().into_iter().next().expect("a window of course A");
    let rect = mark.layout.outline().bounds();
    map_point(Point::new(rect.mid_x(), rect.min_y()), &mark.layout)
}

#[test]
fn the_map_shows_only_windows_of_the_top_bar_course_with_their_tags() {
    let mut canvas = map_window_canvas(1);
    let marks = canvas.model.shown_map_windows();
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].label, "練習・窓 1・0°・記号に合わせる");
    assert_eq!(canvas.window_tags(3.0).iter().map(|tag| tag.text.as_str()).collect::<Vec<_>>(), ["練習・窓 1・0°・記号に合わせる"]);
    canvas.model.set_course_id(Some(CourseID::new("b")));
    assert_eq!(canvas.model.shown_map_windows().iter().map(|mark| mark.number).collect::<Vec<_>>(), [2]);
}

#[test]
fn window_marks_answer_only_the_select_tool() {
    let mut canvas = map_window_canvas(1);
    let line = on_line(&canvas);
    let tag = canvas.window_tags(3.0).into_iter().next().expect("a tag");
    assert_eq!(canvas.begin_press(line).target, PressTarget::WindowLine);
    assert_eq!(canvas.begin_press(mid(&tag.rect)).target, PressTarget::WindowTag);
    canvas.model.set_tool(Tool::PrintArea);
    assert_eq!(canvas.model.tool(), &Tool::PrintArea);
    assert_ne!(canvas.begin_press(line).target, PressTarget::WindowLine);
    assert_ne!(canvas.begin_press(mid(&tag.rect)).target, PressTarget::WindowTag);
}

#[test]
fn the_window_tag_wins_over_a_course_control_under_it() {
    let mut canvas = map_window_canvas(1);
    let mark = canvas.model.shown_map_windows().into_iter().next().expect("a window");
    with_sheet_context(|context| canvas.model.set_window_sizing(WindowSizing::Manual, &mark.window, &mark.sheet, context));
    let tag = canvas.window_tags(3.0).into_iter().next().expect("a tag");
    let middle = mid(&tag.rect);
    canvas.model.perform("動かす", |event, _| omstr_edit::event_editing::move_control(event, &ControlID::new("42"), middle));
    assert_eq!(canvas.window_tags(3.0)[0].rect, tag.rect);
    assert!(canvas.model.pick(middle, canvas.tolerance()).is_some());
    assert_eq!(canvas.begin_press(middle).target, PressTarget::WindowTag);
    canvas.click(middle.x, middle.y);
    assert_eq!(canvas.model.selected_window(), Some(&mark.window));
}

#[test]
fn three_overlapping_tags_of_one_sheet_become_one_and_the_selected_tag_stands_apart() {
    let mut canvas = map_window_canvas(4);
    assert_eq!(canvas.window_tags(3.0).iter().map(|tag| tag.text.as_str()).collect::<Vec<_>>(), ["練習・窓 1〜4"]);
    let second = canvas.model.shown_map_windows().into_iter().find(|mark| mark.number == 2).expect("window 2");
    canvas.model.select_window_on_map(&MapWindowHit::new(second.sheet.clone(), second.window.clone()), None);
    let tags = canvas.window_tags(3.0);
    assert_eq!(tags.iter().map(|tag| tag.text.as_str()).collect::<Vec<_>>(), ["練習・窓 1・3・4", "練習・窓 2・0°・記号に合わせる"]);
    assert!(!intersects(&tags[0].rect, &tags[1].rect));
}

#[test]
fn two_overlapping_tags_stack_instead_of_merging() {
    let canvas = map_window_canvas(2);
    let tags = canvas.window_tags(3.0);
    assert_eq!(tags.len(), 2);
    assert!(!intersects(&tags[0].rect, &tags[1].rect));
}

#[test]
fn the_canvas_tag_merges_splits_at_one_place_and_opens_the_card_of_the_youngest_range() {
    let mut canvas = split_canvas(4.0);
    let tags = canvas.split_tags(4.0);
    assert_eq!(tags.iter().map(|tag| tag.text.as_str()).collect::<Vec<_>>(), ["ここから分割範囲 2・3"]);
    let tag = &tags[0];
    assert!(!contains(&tag.rect, Point::new(30.0, -15.0)));
    let centre = mid(&tag.rect);
    let pending = canvas.begin_press(centre);
    assert_eq!(pending.target, PressTarget::SplitTag);
    canvas.model.release_click(&pending);
    assert_eq!(canvas.model.selection(), Some(&Selection::Control(CourseControlID::new("フリップ練習-a"))));
    assert_eq!(canvas.model.card(), Some(&MapCard::Selection));
    assert_eq!(canvas.model.tool(), &Tool::Select);
    canvas.model.close_card();
    canvas.model.set_tool(Tool::Add(omstr_model::event::ControlKind::Control));
    assert_ne!(canvas.begin_press(centre).target, PressTarget::SplitTag);
    canvas.model.set_stage(Stage::WhiteAndSpecial);
    assert_eq!(canvas.split_tags(4.0), []);
}

fn tag(text: &str, rect: Rect) -> MapWindowTag {
    MapWindowTag { text: text.to_string(), rect, sheet: SheetID::new("s"), window: SheetWindowID::new(text), selected: false }
}

#[test]
fn a_tag_answers_on_its_low_edges_and_not_on_its_high_edges() {
    let mut canvas = map_window_canvas(1);
    let tolerance = canvas.tolerance();
    let tag = canvas.window_tags(4.0 / tolerance).into_iter().next().expect("a tag");
    let inside = [point(tag.rect.min_x(), tag.rect.min_y()), point(tag.rect.max_x() - 1e-9, tag.rect.max_y() - 1e-9)];
    let outside = [point(tag.rect.max_x(), tag.rect.mid_y()), point(tag.rect.mid_x(), tag.rect.max_y()), point(tag.rect.min_x() - 1e-9, tag.rect.mid_y())];
    for at in inside {
        assert!(canvas.hits(at).window_tag.is_some(), "{at:?}");
    }
    for at in outside {
        let hit = canvas.hits(at).window_tag;
        assert!(hit.is_none(), "{at:?}");
    }
    let text = BundledTagFont(&canvas.fonts).measure(&tag.text).expect("glyphs");
    let points_per_mm = 4.0 / tolerance;
    assert!(canvas.hits(point(tag.rect.min_x() + (text.width + 7.9) / points_per_mm, tag.rect.mid_y())).window_tag.is_some());
    assert!(canvas.hits(point(tag.rect.min_x() + (text.width + 8.1) / points_per_mm, tag.rect.mid_y())).window_tag.is_none());
    assert!(canvas.hits(point(tag.rect.mid_x(), tag.rect.min_y() + (text.height + 1.9) / points_per_mm)).window_tag.is_some());
    assert!(canvas.hits(point(tag.rect.mid_x(), tag.rect.min_y() + (text.height + 2.1) / points_per_mm)).window_tag.is_none());
    assert_eq!(canvas.begin_press(inside[0]).target, PressTarget::WindowTag);
    canvas.model.set_stage(Stage::Course);
    assert!(canvas.hits(inside[0]).window_tag.is_none());
}

#[test]
fn rectangles_that_only_share_an_edge_neither_merge_nor_stack() {
    let left = Rect::new(0.0, 0.0, 10.0, 4.0);
    let right = Rect::new(10.0, 0.0, 10.0, 4.0);
    let above = Rect::new(0.0, 4.0, 10.0, 4.0);
    assert!(!intersects(&left, &right));
    assert!(!intersects(&left, &above));
    assert!(intersects(&left, &Rect::new(9.999, 3.999, 1.0, 1.0)));
    let tags = vec![tag("1", left), tag("2", right), tag("3", above)];
    assert_eq!(overlapping_clusters(&tags).iter().map(Vec::len).collect::<Vec<_>>(), [1, 1, 1]);
    assert_eq!(stacked(tags.clone(), 0.5).into_iter().map(|tag| tag.rect).collect::<Vec<_>>(), tags.iter().map(|tag| tag.rect).collect::<Vec<_>>());
}

#[test]
fn three_touching_tags_merge_into_one_cluster_in_their_order_and_stacking_moves_a_tag_above_its_blocker() {
    let tags = vec![tag("1", Rect::new(0.0, 0.0, 10.0, 4.0)), tag("2", Rect::new(30.0, 0.0, 10.0, 4.0)), tag("3", Rect::new(5.0, 1.0, 30.0, 2.0))];
    let clusters = overlapping_clusters(&tags);
    assert_eq!(clusters.len(), 1);
    assert_eq!(clusters[0].iter().map(|tag| tag.text.as_str()).collect::<Vec<_>>(), ["1", "2", "3"]);
    let placed = stacked(tags, 0.5);
    assert_eq!(placed[2].rect, Rect::new(5.0, 4.5, 30.0, 2.0));
}

#[test]
fn the_number_list_names_a_run_with_a_wave_dash_and_a_gap_with_dots() {
    assert_eq!(number_list(&[]), "");
    assert_eq!(number_list(&[3]), "3");
    assert_eq!(number_list(&[1, 2, 3, 4]), "1〜4");
    assert_eq!(number_list(&[1, 3, 4]), "1・3・4");
}

#[test]
fn a_tag_is_its_text_plus_eight_by_two_points_divided_by_the_points_per_millimetre() {
    let recorded = RecordedTagSizes([("A".to_string(), TextSize { width: 22.0, height: 13.0 })].into_iter().collect());
    assert_eq!(tag_size(&recorded, "A", 3.0), Ok(TextSize { width: 10.0, height: 5.0 }));
    assert_eq!(tag_size(&recorded, "A", 6.0), Ok(TextSize { width: 5.0, height: 2.5 }));
}

#[test]
fn a_japanese_tag_without_the_japanese_font_fails_instead_of_counting_its_characters_as_nothing() {
    let latin = FontLibrary::latin_only();
    let measured = BundledTagFont(&latin).measure("練習・窓 1");
    assert_eq!(measured, Err(MissingGlyphs { text: "練習・窓 1".to_string(), missing: vec!['練', '習', '・', '窓'] }));
    assert!(BundledTagFont(&latin).measure("Window 1").is_ok());
}

#[test]
fn japanese_in_a_tag_makes_it_wider_than_the_same_tag_without_it() {
    let fonts = canvas_support::japanese_fonts();
    let measure = BundledTagFont(&fonts);
    let with = measure.measure("練習・窓 1").expect("glyphs");
    let without = measure.measure(" 1").expect("glyphs");
    assert!(with.width > without.width + 4.0 * 11.0 * 0.9, "{with:?} {without:?}");
    assert!(with.height > 0.0);
}

#[test]
#[expect(clippy::approx_constant, reason = "Swift 版の awayFromNumber が返す 4 桁の値を期待値にする")]
fn a_split_tag_points_away_from_the_number_and_lacking_one_down_to_the_right() {
    let fallback = away_from_number(None, Point::new(10.0, 10.0));
    assert_eq!((fallback.x, fallback.y), (0.7071, -0.7071));
    let label = omstr_model::course_layout::NumberLabel {
        course_control: CourseControlID::new("x"),
        text: "1".to_string(),
        center: omstr_model::primitives::MapPoint::new(13.0, 14.0),
        digit_height: 4.0,
    };
    let away = away_from_number(Some(&label), Point::new(10.0, 10.0));
    assert_eq!((away.x, away.y), (-0.6, -0.8));
    let on_top = omstr_model::course_layout::NumberLabel { center: omstr_model::primitives::MapPoint::new(10.0, 10.0), ..label };
    let same = away_from_number(Some(&on_top), Point::new(10.0, 10.0));
    assert_eq!((same.x, same.y), (0.7071, -0.7071));
}

#[test]
fn windows_of_another_course_neither_show_tags_nor_answer_a_press() {
    let mut canvas = map_window_canvas(1);
    canvas.model.set_course_id(Some(CourseID::new("b")));
    let b = canvas.model.shown_map_windows().into_iter().next().expect("the window of course B");
    with_sheet_context(|context| {
        canvas.model.set_window_sizing(WindowSizing::Manual, &b.window, &b.sheet, context);
        canvas.model.resize_window(&b.window, &b.sheet, omstr_model::sheet_layout::SheetSize::new(b.layout.size.width + 60.0, b.layout.size.height + 60.0), context);
    });
    let b_tag = canvas.window_tags(3.0).into_iter().next().expect("the tag of course B");
    let b_line = on_line(&canvas);
    let b_window = MapWindowHit::new(b_tag.sheet.clone(), b_tag.window.clone());
    assert_eq!(canvas.hits(mid(&b_tag.rect)).window_tag, Some(b_window.clone()));
    assert_eq!(canvas.hits(b_line).window_line, Some(b_window.clone()));
    canvas.model.set_course_id(Some(CourseID::new("a")));
    assert_eq!(canvas.window_tags(3.0).len(), 1);
    assert!(canvas.window_tags(3.0).iter().all(|tag| tag.window != b_tag.window));
    assert_eq!(canvas.hits(mid(&b_tag.rect)).window_tag, None);
    assert_eq!(canvas.hits(b_line).window_line, None);
    let _ = b_window;
}

#[test]
fn only_the_selected_window_of_the_open_sheet_stands_apart_and_closing_the_sheet_merges_it_back() {
    let mut canvas = map_window_canvas(4);
    let second = canvas.model.shown_map_windows().into_iter().find(|mark| mark.number == 2).expect("window 2");
    canvas.model.select_window_on_map(&MapWindowHit::new(second.sheet.clone(), second.window.clone()), None);
    assert_eq!(canvas.model.shown_map_windows().iter().filter(|mark| mark.selected).map(|mark| mark.number).collect::<Vec<_>>(), [2]);
    let apart = canvas.window_tags(3.0).into_iter().find(|tag| tag.selected).expect("the selected tag");
    assert_eq!(canvas.hits(mid(&apart.rect)).window_tag, Some(MapWindowHit::new(second.sheet.clone(), second.window.clone())));
    canvas.model.sheet_page_did_close();
    assert!(canvas.model.shown_map_windows().iter().all(|mark| !mark.selected));
    assert_eq!(canvas.window_tags(3.0).len(), 1);
    canvas.model.enter(Stage::Course);
    assert!(canvas.model.shown_map_windows().is_empty());
    assert!(canvas.window_tags(3.0).is_empty());
    let _ = CourseID::new("a");
}
