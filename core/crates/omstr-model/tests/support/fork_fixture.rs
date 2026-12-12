#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use omstr_model::competition_class::{CompetitionClass, CompetitionClassID};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, CourseKind, Event};
use omstr_model::forking::{Branch, BranchID, Fork, ForkID, ForkingError, Loop, LoopID};
use omstr_model::primitives::MapPoint;
use omstr_model::relay::{RelayLeg, Team, TeamID};

pub struct ForkFixture {
    pub event: Event,
    fork_count: usize,
    loop_count: usize,
    placements: usize,
}

impl ForkFixture {
    pub fn new() -> ForkFixture {
        let mut event = Event::new("Forks", 10000);
        event.controls.push(Control::new(ControlID::new("S1"), "S1", ControlKind::Start, MapPoint { x: 0.0, y: 0.0 }));
        event.controls.push(Control::new(ControlID::new("F1"), "F1", ControlKind::Finish, MapPoint { x: 0.0, y: -10.0 }));
        ForkFixture { event, fork_count: 0, loop_count: 0, placements: 0 }
    }

    pub fn c(&mut self, code: &str) -> CourseElement {
        if self.event.control(&ControlID::new(code)).is_none() {
            let index = self.event.controls.len() as f64;
            let kind = if code.starts_with('S') {
                ControlKind::Start
            } else if code.starts_with('F') {
                ControlKind::Finish
            } else {
                ControlKind::Control
            };
            let position = MapPoint { x: 20.0 + 7.0 * (index % 9.0), y: -5.0 - 6.0 * (index / 9.0).floor() };
            self.event.controls.push(Control::new(ControlID::new(code), code, kind, position));
        }
        self.placements += 1;
        CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{code}@{}", self.placements)), ControlID::new(code)))
    }

    pub fn cs(&mut self, codes: &str) -> Vec<CourseElement> {
        codes.split(' ').filter(|code| !code.is_empty()).map(|code| self.c(code)).collect()
    }

    pub fn try_fork(&mut self, branches: Vec<Vec<CourseElement>>) -> Result<ForkID, ForkingError> {
        self.fork_count += 1;
        let id = ForkID::new(format!("fork{}", self.fork_count));
        let fork = Fork { id: id.clone(), branches: numbered_branches(id.raw_value(), branches) };
        self.event.set_fork(fork)?;
        Ok(id)
    }

    pub fn fork(&mut self, branches: Vec<Vec<CourseElement>>) -> ForkID {
        self.try_fork(branches).expect("a valid fork")
    }

    pub fn loop_of(&mut self, centre: &str, branches: Vec<Vec<CourseElement>>) -> CourseElement {
        self.loop_count += 1;
        let id = LoopID::new(format!("loop{}", self.loop_count));
        let CourseElement::Control(center) = self.c(centre) else { unreachable!() };
        let branches = numbered_branches(id.raw_value(), branches);
        CourseElement::Loop(Loop { id, center, branches })
    }

    pub fn course(&mut self, name: &str, elements: Vec<CourseElement>) -> CourseID {
        self.course_of_kind(name, elements, CourseKind::RelayLeg)
    }

    pub fn course_of_kind(&mut self, name: &str, elements: Vec<CourseElement>, kind: CourseKind) -> CourseID {
        let mut course = Course::new(CourseID::new(name), name, 10000);
        course.kind = kind;
        course.elements = elements;
        let id = course.id.clone();
        self.event.courses.push(course);
        id
    }

    pub fn relay(&mut self, name: &str, legs: &[CourseID], teams: i64) -> CompetitionClassID {
        let id = CompetitionClassID::new(name);
        self.event.classes.push(CompetitionClass {
            id: id.clone(),
            name: name.to_string(),
            course_id: None,
            relay_legs: Some(legs.iter().map(|leg| RelayLeg { course_id: Some(leg.clone()) }).collect()),
        });
        for number in 1..=teams {
            self.event.teams.push(Team {
                id: TeamID::new(format!("{name}-team{number}")),
                number,
                name: format!("チーム {number}"),
                class_id: id.clone(),
            });
        }
        id
    }

    pub fn course_named(&self, id: &CourseID) -> &Course {
        self.event.course(id).expect("a course of the fixture")
    }
}

fn numbered_branches(owner: &str, branches: Vec<Vec<CourseElement>>) -> Vec<Branch> {
    branches
        .into_iter()
        .enumerate()
        .map(|(index, elements)| Branch { id: BranchID::new(format!("{owner}-{}", index + 1)), elements })
        .collect()
}

pub fn counting_random() -> impl FnMut() -> [u8; 16] {
    let mut next: u128 = 0;
    move || {
        next += 1;
        next.to_be_bytes()
    }
}
