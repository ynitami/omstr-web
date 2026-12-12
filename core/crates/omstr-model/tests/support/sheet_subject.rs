#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use omstr_model::course_mask::{CourseMask, MaskSection, MaskSectionID, MaskStyle};
use omstr_model::event::{
    AngleGap, Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, Leg, LegID, LegSegment,
    SpecialSymbol, SpecialSymbolID,
};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::symbology::CourseSymbolID;

pub fn course_id() -> CourseID {
    CourseID::new("course-turn")
}

pub fn pivot() -> MapPoint {
    MapPoint::new(26.0, -33.5)
}

fn special(id: usize, symbol: CourseSymbolID, points: &[(f64, f64)], angle_degrees: f64, courses: Option<Vec<CourseID>>) -> SpecialSymbol {
    SpecialSymbol {
        id: SpecialSymbolID::new(format!("special-{id}")),
        symbol,
        points: points.iter().map(|&(x, y)| MapPoint::new(x, y)).collect(),
        angle_degrees,
        courses,
    }
}

pub fn event(far_special: bool) -> Event {
    let mut event = Event::new("Sheet", 10000);
    let spots = [
        ("s", ControlKind::Start, 10.0, -12.0),
        ("41", ControlKind::Control, 31.0, -9.0),
        ("42", ControlKind::Control, 47.0, -26.0),
        ("43", ControlKind::Control, 38.0, -47.0),
        ("44", ControlKind::Control, 18.0, -38.0),
        ("f", ControlKind::Finish, 6.0, -55.0),
    ];
    event.controls = spots.iter().map(|&(id, kind, x, y)| Control::new(ControlID::new(id), id, kind, MapPoint::new(x, y))).collect();
    let mut leg = Leg::new(LegID::new("leg-0"), ControlID::new("42"), ControlID::new("43"));
    leg.shape = vec![LegSegment { bend: Some(MapPoint::new(52.0, -40.0)), ..LegSegment::default() }];
    let mut course = Course::new(course_id(), "回す", 10000);
    course.legs = vec![leg];
    course.elements = spots
        .iter()
        .map(|&(id, _, _, _)| {
            let mut control = CourseControl::new(CourseControlID::new(format!("cc-{id}")), ControlID::new(id));
            match id {
                "41" => control.number_offset = Some(MapPoint::new(4.1, 2.3)),
                "43" => control.number_offset = Some(MapPoint::new(-3.7, -1.9)),
                "42" => control.circle_gaps = vec![AngleGap { start_degrees: 20.0, sweep_degrees: 50.0 }],
                _ => {}
            }
            CourseElement::Control(control)
        })
        .collect();
    course.mask = Some(CourseMask {
        sections: vec![MaskSection::new(MaskSectionID::new("section-0"), CourseControlID::new("cc-43"), CourseControlID::new("cc-44"), MaskStyle::Corridor)],
        ..CourseMask::default()
    });
    course.print_area = Some(MapRect::new(0.0, -70.0, 70.0, 0.0));
    event.courses = vec![course];
    let mine = Some(vec![course_id()]);
    event.special_symbols = vec![
        special(0, CourseSymbolID::CrossingPoint, &[(27.0, -30.0)], 25.0, mine.clone()),
        special(1, CourseSymbolID::FirstAidPost, &[(44.0, -12.0)], 0.0, mine.clone()),
        special(2, CourseSymbolID::RefreshmentPoint, &[(23.0, -22.0)], 0.0, mine.clone()),
        special(3, CourseSymbolID::OutOfBoundsArea, &[(52.0, -50.0), (62.0, -50.0), (60.0, -60.0)], 0.0, mine),
    ];
    if far_special {
        event.special_symbols.push(special(4, CourseSymbolID::OutOfBoundsArea, &[(300.0, -300.0), (320.0, -300.0), (320.0, -320.0)], 0.0, None));
    }
    event
}
