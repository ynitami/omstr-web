mod support;

use omstr_edit::sheet_editing::{add_sheet, add_window, NewWindow};
use omstr_model::control_description::DescriptionPlacement;
use omstr_model::course_splits::{CourseSplit, SplitRangeReference};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::sheet::PaperPoint;
use omstr_model::symbology::CourseSymbolCatalog;
use support::{ids, state, with_sheet_context};

fn course() -> CourseID {
    CourseID::new("a")
}

fn event() -> Event {
    let mut event = Event::new("Kept", 10000);
    let spots = [("s", ControlKind::Start, 10.0, -12.0), ("41", ControlKind::Control, 31.0, -9.0), ("42", ControlKind::Control, 47.0, -26.0), ("f", ControlKind::Finish, 6.0, -55.0)];
    event.controls = spots.iter().map(|(id, kind, x, y)| Control::new(ControlID::new(*id), *id, *kind, MapPoint::new(*x, *y))).collect();
    let mut first = Course::new(course(), "控え", 10000);
    first.elements = spots
        .iter()
        .map(|(spot, ..)| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("a-{spot}")), ControlID::new(*spot))))
        .collect();
    first.print_area = Some(MapRect::new(0.0, -70.0, 70.0, 0.0));
    event.courses = vec![first];
    with_sheet_context(|context| {
        let sheet = add_sheet(&mut event, &mut ids);
        add_window(&mut event, &sheet, NewWindow { course: Some(&course()), range: None, at: Some(PaperPoint::new(60.0, 60.0)) }, context, &mut ids).unwrap();
        add_window(&mut event, &sheet, NewWindow { course: Some(&course()), range: None, at: Some(PaperPoint::new(200.0, 60.0)) }, context, &mut ids).unwrap();
    });
    event
}

type NamedEdit<'a> = (&'a str, &'a dyn Fn(&mut Event));

fn assert_kept_layouts_match_fresh_ones(edits: &[NamedEdit]) {
    let mut model = state(event());
    for (name, edit) in edits {
        let sheet = model.event().sheets[0].clone();
        let _ = model.window_layouts(&sheet);
        let mut edited = model.event().clone();
        edit(&mut edited);
        model.replace_without_undo(edited);
        let sheet = model.event().sheets[0].clone();
        assert_eq!(model.window_layouts(&sheet), model.event().window_layouts(&sheet, CourseSymbolCatalog::isom2017_2()), "{name}");
    }
}

#[test]
fn kept_window_layouts_follow_every_edit_of_the_sheet_and_the_course() {
    assert_kept_layouts_match_fresh_ones(&[
        ("窓を紙で動かす", &|event| event.sheets[0].windows[0].paper_center = PaperPoint::new(90.0, 80.0)),
        ("窓を回す", &|event| event.sheets[0].windows[1].rotation_degrees = 30.0),
        ("同じ角度に回す", &|event| event.sheets[0].windows[0].rotation_degrees = 30.0),
        ("コントロールを動かす", &|event| event.controls[2].position = MapPoint::new(52.0, -30.0)),
        ("印刷範囲を動かす", &|event| event.courses[0].print_area = Some(MapRect::new(10.0, -80.0, 70.0, 0.0))),
        ("定義表を置く", &|event| event.courses[0].description_placement = Some(DescriptionPlacement { top_left: MapPoint::new(40.0, -5.0), cell_size: 6.0 })),
        ("コースを分ける", &|event| {
            if let CourseElement::Control(control) = &mut event.courses[0].elements[1] {
                control.split = Some(CourseSplit::default());
            }
        }),
        ("窓を分割範囲の窓にする", &|event| event.sheets[0].windows[1].range = Some(SplitRangeReference { after: Some(CourseControlID::new("a-41")) })),
        ("印刷縮尺を替える", &|event| event.courses[0].print_scale = 15000),
        ("窓を消す", &|event| {
            event.sheets[0].windows.remove(0);
        }),
    ]);
}
