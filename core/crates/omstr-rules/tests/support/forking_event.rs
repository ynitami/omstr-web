#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use omstr_model::competition_class::{CompetitionClass, CompetitionClassID};
use omstr_model::control_description::ControlDescription;
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::forking::{Branch, BranchID, Fork, ForkID};
use omstr_model::primitives::MapPoint;
use omstr_model::relay::{RelayLeg, Team, TeamID};

pub struct ForkingEvent {
    pub event: Event,
    placements: usize,
}

pub fn feature_description() -> ControlDescription {
    ControlDescription { feature: Some("1.3".to_string()), ..ControlDescription::default() }
}

impl ForkingEvent {
    pub fn new() -> ForkingEvent {
        ForkingEvent { event: Event::new("Forks", 10000), placements: 0 }
    }

    pub fn c(&mut self, code: &str, x: f64, y: f64) -> CourseElement {
        if self.event.control(&ControlID::new(code)).is_none() {
            let kind = if code.starts_with('S') {
                ControlKind::Start
            } else if code.starts_with('F') {
                ControlKind::Finish
            } else {
                ControlKind::Control
            };
            let mut control = Control::new(ControlID::new(code), code, kind, MapPoint { x, y });
            control.description = feature_description();
            self.event.controls.push(control);
        }
        self.placements += 1;
        CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{code}@{}", self.placements)), ControlID::new(code)))
    }

    pub fn fork(&mut self, id: &str, branches: Vec<Vec<CourseElement>>) -> CourseElement {
        let branches = branches
            .into_iter()
            .enumerate()
            .map(|(index, elements)| Branch { id: BranchID::new(format!("{id}-{}", index + 1)), elements })
            .collect();
        self.event.set_fork(Fork { id: ForkID::new(id), branches }).expect("a valid fork");
        CourseElement::Fork(ForkID::new(id))
    }

    pub fn course(&mut self, name: &str, elements: Vec<CourseElement>) -> Course {
        let mut course = Course::new(CourseID::new(name), name, 10000);
        course.elements = elements;
        self.event.courses.push(course.clone());
        course
    }

    pub fn relay(&mut self, name: &str, legs: &[&Course], teams: i64) -> CompetitionClassID {
        let id = CompetitionClassID::new(name);
        self.event.classes.push(CompetitionClass {
            id: id.clone(),
            name: name.to_string(),
            course_id: None,
            relay_legs: Some(legs.iter().map(|course| RelayLeg { course_id: Some(course.id.clone()) }).collect()),
        });
        for number in 1..=teams {
            self.event.teams.push(Team {
                id: TeamID::new(format!("{name}-{number}")),
                number,
                name: format!("チーム {number}"),
                class_id: id.clone(),
            });
        }
        id
    }

    pub fn balanced_relay(east_branch_x: f64) -> (ForkingEvent, Course, CompetitionClassID) {
        let mut f = ForkingEvent::new();
        let branches = vec![vec![f.c("31", 10.0, 10.0)], vec![f.c("32", east_branch_x, -10.0)]];
        let split = f.fork("x", branches);
        let elements = vec![f.c("S1", 0.0, 0.0), split, f.c("33", 30.0, 0.0), f.c("F1", 40.0, 0.0)];
        let course = f.course("Leg", elements);
        let relay = f.relay("Relay", &[&course, &course], 2);
        (f, course, relay)
    }
}
