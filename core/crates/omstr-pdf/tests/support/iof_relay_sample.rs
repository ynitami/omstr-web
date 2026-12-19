use omstr_model::competition_class::{CompetitionClass, CompetitionClassID};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, CourseKind, Event, Underlay, UnderlayID, UnderlayKind};
use omstr_model::forking::{Branch, BranchID, Fork, ForkID, Loop, LoopID};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::relay::{Competitor, CompetitorID, RelayLeg};

pub fn counting_random() -> impl FnMut() -> [u8; 16] {
    let mut next: u128 = 0;
    move || {
        next += 1;
        next.to_be_bytes()
    }
}

pub fn iof_course(name: &str, controls: &[&str]) -> Course {
    let mut course = Course::new(CourseID::new(name), name, 10000);
    course.elements = controls
        .iter()
        .enumerate()
        .map(|(index, id)| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{name}-{index}")), ControlID::new(*id))))
        .collect();
    course
}

fn plain_class(name: &str, course: Option<&str>) -> CompetitionClass {
    CompetitionClass { id: CompetitionClassID::new(format!("class-{name}")), name: name.to_string(), course_id: course.map(CourseID::new), relay_legs: None }
}

pub fn iof_sample_event() -> Event {
    let mut event = Event::new("Sample & <Test>", 10000);
    let mut map = Underlay::new(UnderlayID::new("map"), UnderlayKind::Ocad, "MAP.ocd");
    map.extent = Some(MapRect { min_x: 5.0, min_y: -300.0, max_x: 400.0, max_y: 10.0 });
    event.reference_underlay_id = Some(map.id.clone());
    event.underlays = vec![map];
    let control = |id: &str, code: &str, kind: ControlKind, x: f64, y: f64| Control::new(ControlID::new(id), code, kind, MapPoint { x, y });
    event.controls = vec![
        control("s1", "S1", ControlKind::Start, 10.0, -20.0),
        control("c31", "31", ControlKind::Control, 40.0, -20.0),
        control("issue", "", ControlKind::MapIssue, 40.0, -60.0),
        control("c32", "32", ControlKind::Control, 40.0, -100.0),
        control("f1", "F1", ControlKind::Finish, 100.0, -100.0),
    ];
    event.courses = vec![
        iof_course("A", &["s1", "c31", "issue", "c32", "f1"]),
        iof_course("Loop", &["s1", "c31", "c32", "s1"]),
        iof_course("Open", &["s1", "c31", "c32"]),
        iof_course("Tiny", &["s1"]),
    ];
    event.classes = vec![plain_class("M21", Some("A")), plain_class("W21", Some("A")), plain_class("Open", Some("Open")), plain_class("Unassigned", None)];
    event
}

pub struct IofRelaySample {
    pub event: Event,
    pub relay_id: CompetitionClassID,
    placements: usize,
}

impl IofRelaySample {
    fn new() -> IofRelaySample {
        IofRelaySample { event: iof_sample_event(), relay_id: CompetitionClassID::new("relay"), placements: 0 }
    }

    pub fn forked() -> IofRelaySample {
        let mut sample = IofRelaySample::new();
        sample.add_controls(&["33", "34", "35", "36", "37", "38", "39"]);
        let branches = vec![sample.branch("x1", &["33"]), sample.branch("x2", &["34"]), sample.branch("x3", &["35"])];
        let fork = Fork { id: ForkID::new("fork-x"), branches };
        sample.event.set_fork(fork).expect("the sample fork");
        let center = sample.control("37");
        let loop_branches = vec![sample.branch("y1", &["38"]), sample.branch("y2", &["39"])];
        let loop_y = Loop { id: LoopID::new("loop-y"), center, branches: loop_branches };
        let ra = vec![
            CourseElement::Control(sample.control("s1")),
            CourseElement::Control(sample.control("c31")),
            CourseElement::Fork(ForkID::new("fork-x")),
            CourseElement::Control(sample.control("36")),
            CourseElement::Loop(loop_y),
            CourseElement::Control(sample.control("f1")),
        ];
        sample.add_course("RA", ra);
        let rb = vec![
            CourseElement::Control(sample.control("s1")),
            CourseElement::Control(sample.control("c31")),
            CourseElement::Fork(ForkID::new("fork-x")),
            CourseElement::Control(sample.control("36")),
            CourseElement::Control(sample.control("c32")),
            CourseElement::Control(sample.control("f1")),
        ];
        sample.add_course("RB", rb);
        let legs = ["RA", "RA", "RB"].iter().map(|name| RelayLeg { course_id: Some(CourseID::new(*name)) }).collect();
        sample.event.classes.push(CompetitionClass { id: sample.relay_id.clone(), name: "Relay".to_string(), course_id: None, relay_legs: Some(legs) });
        let relay = sample.relay_id.clone();
        sample.event.add_teams(6, &relay, 1, &mut counting_random());
        let first = sample.event.teams_of(&relay)[0].id.clone();
        sample.event.competitors.push(Competitor { id: CompetitorID::new("competitor-1"), number: None, name: "競技者 1".to_string(), class_id: relay.clone(), team_id: Some(first), leg: Some(1) });
        sample.event.assign_relay(&relay).expect("the sample relay");
        sample
    }

    pub fn over_the_limit() -> IofRelaySample {
        let mut sample = IofRelaySample::new();
        let codes = ["33", "34", "35", "36", "37", "38", "39"];
        sample.add_controls(&codes);
        let center = sample.control("c32");
        let branches = codes.iter().map(|code| sample.branch(&format!("big-{code}"), &[code])).collect();
        let big = vec![CourseElement::Control(sample.control("s1")), CourseElement::Loop(Loop { id: LoopID::new("loop-big"), center, branches }), CourseElement::Control(sample.control("f1"))];
        sample.add_course("Big", big);
        let legs = vec![RelayLeg { course_id: Some(CourseID::new("Big")) }];
        sample.event.classes.push(CompetitionClass { id: sample.relay_id.clone(), name: "Relay".to_string(), course_id: None, relay_legs: Some(legs) });
        let relay = sample.relay_id.clone();
        sample.event.add_teams(7, &relay, 1, &mut counting_random());
        sample
    }

    fn add_controls(&mut self, codes: &[&str]) {
        for (index, code) in codes.iter().enumerate() {
            let position = MapPoint { x: 120.0 + 20.0 * index as f64, y: -40.0 - 15.0 * (index % 3) as f64 };
            self.event.controls.push(Control::new(ControlID::new(*code), *code, ControlKind::Control, position));
        }
    }

    fn control(&mut self, id: &str) -> CourseControl {
        self.placements += 1;
        CourseControl::new(CourseControlID::new(format!("{id}@{}", self.placements)), ControlID::new(id))
    }

    fn branch(&mut self, id: &str, controls: &[&str]) -> Branch {
        Branch { id: BranchID::new(id), elements: controls.iter().map(|control| CourseElement::Control(self.control(control))).collect() }
    }

    fn add_course(&mut self, name: &str, elements: Vec<CourseElement>) {
        let mut course = Course::new(CourseID::new(name), name, 10000);
        course.kind = CourseKind::RelayLeg;
        course.elements = elements;
        self.event.courses.push(course);
    }
}
