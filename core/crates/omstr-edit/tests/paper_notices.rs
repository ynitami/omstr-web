mod support;

use omstr_edit::course_checks::CourseChecks;
use omstr_edit::every_course_notices::notices_of_every_course;
use omstr_edit::finding_destinations::FindingTarget;
use omstr_edit::finding_stages::stage_of_paper_notice;
use omstr_edit::finding_summary::{Cancelled, FindingObject};
use omstr_edit::paper_notices::{paper_notices, PaperNoticeKind};
use omstr_edit::press_rules::Stage;
use omstr_edit::sheet_notices::SheetNoticeContext;
use omstr_model::control_description::ControlDescription;
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::sheet_title::TitleMeasures;
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_text::FontLibrary;

fn event(far_control_at: f64, print_scale: i64) -> Event {
    let mut event = Event::new("Paper", 10000);
    let start = Control::new(ControlID::new("start"), "S1", ControlKind::Start, MapPoint::new(0.0, 0.0));
    let far = Control::new(ControlID::new("far"), "31", ControlKind::Control, MapPoint::new(far_control_at, 0.0));
    event.controls = vec![start.clone(), far.clone()];
    let placed = |control: &Control, course: &str| {
        CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{course}-{}", control.code)), control.id.clone()))
    };
    let mut a = Course::new(CourseID::new("A"), "A", print_scale);
    a.elements = vec![placed(&start, "A"), placed(&far, "A")];
    let mut b = Course::new(CourseID::new("B"), "B", print_scale);
    b.elements = vec![placed(&start, "B")];
    event.courses = vec![a, b];
    event
}

#[test]
fn a_course_that_does_not_fit_its_paper_gets_one_notice_that_names_the_paper_and_leads_to_the_print_area_page() {
    let event = event(450.0, 10000);
    let notices = paper_notices(&event);
    assert_eq!(notices.iter().map(|notice| notice.course.clone()).collect::<Vec<_>>(), vec![CourseID::new("A")]);
    let notice = &notices[0];
    assert_eq!(notice.kind, PaperNoticeKind::CourseDoesNotFitPaper);
    assert_eq!(notice.message(), "コースが印刷範囲（A4 横）に入りません（1:10000）");
    assert_eq!(notice.destination().stage, Stage::Output);
    assert_eq!(notice.destination().course, Some(CourseID::new("A")));
    assert_eq!(notice.destination().target, FindingTarget::PrintArea(CourseID::new("A")));
    assert_eq!(notice.destination().label(&event, Some(&CourseID::new("A"))), "印刷範囲を見る →");
    assert_eq!(stage_of_paper_notice(notice), Stage::Output);
}

#[test]
fn a_course_that_fits_gets_no_notice_and_a_larger_scale_can_make_it_fit() {
    assert_eq!(paper_notices(&event(250.0, 10000)), vec![]);
    assert_eq!(paper_notices(&event(380.0, 10000)).len(), 1);
    assert_eq!(paper_notices(&event(380.0, 15000)), vec![]);
}

#[test]
fn the_notice_follows_the_chosen_paper_and_where_its_frame_sits() {
    let mut event = event(100.0, 10000);
    event.courses[1].print_area = Some(MapRect { min_x: -210.0, min_y: -148.5, max_x: 210.0, max_y: 148.5 });
    assert_eq!(paper_notices(&event), vec![]);
    event.courses[1].print_area = Some(MapRect { min_x: 500.0, min_y: 0.0, max_x: 648.0, max_y: 210.0 });
    let notices = paper_notices(&event);
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].course, CourseID::new("B"));
    assert_eq!(notices[0].message(), "コースが印刷範囲（A5 縦）に入りません（1:10000）");
}

fn context_notices(event: &Event, should_stop: &mut impl FnMut() -> bool) -> Result<omstr_edit::every_course_notices::EveryCourseNotices, Cancelled> {
    let checks = CourseChecks::new(event, vec![]);
    let library = FontLibrary::latin_only();
    let measures = TitleMeasures::BUNDLED;
    let context = SheetNoticeContext { library: &library, measures: &measures, catalog: CourseSymbolCatalog::isom2017_2() };
    notices_of_every_course(&checks, event, None, &context, should_stop)
}

#[test]
fn every_course_notices_carry_the_paper_notices() {
    let event = event(450.0, 10000);
    let notices = context_notices(&event, &mut || false).unwrap();
    assert_eq!(notices.paper_notices, paper_notices(&event));
}

#[test]
fn the_check_of_every_course_asks_before_each_course_and_twice_more() {
    let event = event(380.0, 10000);
    let mut asked = 0;
    context_notices(&event, &mut || {
        asked += 1;
        false
    })
    .unwrap();
    assert_eq!(asked, event.courses.len() + 2);

    let mut stop_at_the_last_question = 0;
    let stopped = context_notices(&event, &mut || {
        stop_at_the_last_question += 1;
        stop_at_the_last_question == event.courses.len() + 2
    });
    assert_eq!(stopped, Err(Cancelled));
}

fn two_courses_sharing_an_undescribed_control() -> Event {
    let mut event = Event::new("Shared", 10000);
    let start = Control::new(ControlID::new("s"), "S1", ControlKind::Start, MapPoint::new(0.0, 0.0));
    let shared = Control::new(ControlID::new("a"), "31", ControlKind::Control, MapPoint::new(40.0, 0.0));
    let finish = Control::new(ControlID::new("f"), "F1", ControlKind::Finish, MapPoint::new(80.0, 0.0));
    event.controls = vec![start.clone(), shared.clone(), finish.clone()];
    event.courses = ["A", "B"]
        .iter()
        .map(|name| {
            let mut course = Course::new(CourseID::new(*name), *name, 10000);
            course.elements = [&start, &shared, &finish]
                .iter()
                .map(|control| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{name}-{}", control.code)), control.id.clone())))
                .collect();
            course
        })
        .collect();
    event
}

#[test]
fn the_list_covers_every_course_and_counts_a_shared_control_once() {
    let event = two_courses_sharing_an_undescribed_control();
    let notices = context_notices(&event, &mut || false).unwrap();
    let missing: Vec<_> = notices
        .findings
        .iter()
        .filter(|merged| merged.finding().rule_id == "missing-description" && merged.object == FindingObject::Control(ControlID::new("a")))
        .collect();
    assert_eq!(missing.len(), 1);
    assert_eq!(missing[0].courses(), vec![CourseID::new("A"), CourseID::new("B")]);
}

#[test]
fn an_edit_replaces_the_list_with_the_edited_event() {
    let mut event = two_courses_sharing_an_undescribed_control();
    assert!(context_notices(&event, &mut || false).unwrap().findings.iter().any(|merged| merged.object == FindingObject::Control(ControlID::new("a"))));
    event.controls[1].description = ControlDescription { feature: Some("1.13".to_string()), ..ControlDescription::default() };
    let after = context_notices(&event, &mut || false).unwrap();
    assert!(!after
        .findings
        .iter()
        .any(|merged| merged.finding().rule_id == "missing-description" && merged.object == FindingObject::Control(ControlID::new("a"))));
}
