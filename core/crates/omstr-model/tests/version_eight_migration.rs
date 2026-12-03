mod support;
#[path = "support/fork_fixture.rs"]
mod fork_fixture;
#[path = "support/forking_scenes.rs"]
mod forking_scenes;
#[path = "support/relay_cases.rs"]
mod relay_cases;

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use fork_fixture::ForkFixture;
use omstr_model::event::{
    Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, Leg, LegGap, LegID, LegSegment,
    LengthMeasure, MarkedSpan,
};
use omstr_model::forking::{Branch, BranchID, Fork, ForkCatalog, ForkID, ForkingError};
use omstr_model::leg_pairs::{leg_pairs, main_line_pairs, LegPair};
use omstr_model::primitives::MapPoint;
use omstr_model::project_archive::ProjectArchive;
use omstr_model::project_format::{MigrationChain, ProjectFormat, ProjectFormatError};
use serde_json::{json, Value};
use support::*;

struct PlainWalk<'a> {
    catalog: &'a ForkCatalog,
    pairs: Vec<LegPair>,
    seen: HashSet<LegPair>,
}

impl PlainWalk<'_> {
    fn walk(&mut self, elements: &[CourseElement], entering: Vec<ControlID>) -> Result<Vec<ControlID>, ForkingError> {
        let mut tails = entering;
        for element in elements {
            match element {
                CourseElement::Control(control) => tails = self.arrive(&control.control_id, &tails),
                CourseElement::Fork(id) => {
                    let fork = self.catalog.get(id).ok_or_else(|| ForkingError::UnknownFork(id.clone()))?;
                    if fork.branches.is_empty() {
                        continue;
                    }
                    let mut exits: Vec<ControlID> = Vec::new();
                    for branch in &fork.branches {
                        for exit in self.walk(&branch.elements, tails.clone())? {
                            if !exits.contains(&exit) {
                                exits.push(exit);
                            }
                        }
                    }
                    tails = exits;
                }
                CourseElement::Loop(found) => {
                    let center = &found.center.control_id;
                    tails = self.arrive(center, &tails);
                    for branch in &found.branches {
                        let exits = self.walk(&branch.elements, vec![center.clone()])?;
                        self.arrive(center, &exits);
                    }
                }
            }
        }
        Ok(tails)
    }

    fn arrive(&mut self, control: &ControlID, tails: &[ControlID]) -> Vec<ControlID> {
        for tail in tails {
            let pair = LegPair::new(tail.clone(), control.clone());
            if self.seen.insert(pair.clone()) {
                self.pairs.push(pair);
            }
        }
        vec![control.clone()]
    }
}

fn plain_leg_pairs(elements: &[CourseElement], catalog: &ForkCatalog) -> Result<Vec<LegPair>, ForkingError> {
    let mut walk = PlainWalk { catalog, pairs: Vec::new(), seen: HashSet::new() };
    walk.walk(elements, Vec::new())?;
    Ok(walk.pairs)
}

fn pair(from: &str, to: &str) -> LegPair {
    LegPair::new(ControlID::new(from), ControlID::new(to))
}

fn hand_made_trees() -> Event {
    let mut f = ForkFixture::new();
    let a = f.cs("a");
    let empty_or_a = f.fork(vec![vec![], a]);
    let no_branches = f.fork(vec![]);
    let elements = f.cs("S1 b");
    let mut empty_branch = elements;
    empty_branch.push(CourseElement::Fork(empty_or_a.clone()));
    empty_branch.push(CourseElement::Fork(no_branches.clone()));
    empty_branch.extend(f.cs("F1"));
    f.course("empty-branch", empty_branch);

    let inner = f.cs("c d");
    let just_e = f.cs("e");
    let inner_fork = f.fork(vec![inner, just_e]);
    let loop_branch = vec![f.c("x"), CourseElement::Fork(inner_fork.clone())];
    let other_loop_branch = f.cs("y");
    let looped = f.loop_of("L", vec![loop_branch, other_loop_branch, vec![]]);
    let mut with_loop = f.cs("S1");
    with_loop.push(looped);
    with_loop.extend(f.cs("F1"));
    f.course("loop", with_loop);

    let mut starts_with_fork = vec![CourseElement::Fork(inner_fork.clone()), CourseElement::Fork(empty_or_a.clone())];
    starts_with_fork.extend(f.cs("F1"));
    f.course("starts-with-fork", starts_with_fork);

    let e_then_z = f.cs("e z");
    let enters_at_e = f.fork(vec![e_then_z]);
    let mut overlapping = f.cs("a e a");
    overlapping.push(CourseElement::Fork(enters_at_e.clone()));
    overlapping.extend(f.cs("a"));
    overlapping.push(CourseElement::Fork(enters_at_e.clone()));
    overlapping.push(CourseElement::Fork(empty_or_a.clone()));
    overlapping.extend(f.cs("F1"));
    f.course("tails-overlap-inside", overlapping);

    let mut shared_inner = vec![CourseElement::Fork(empty_or_a.clone())];
    shared_inner.extend(f.cs("q"));
    let mut shared_inner_after_p = f.cs("p");
    shared_inner_after_p.push(CourseElement::Fork(empty_or_a.clone()));
    let shared = f.fork(vec![shared_inner, shared_inner_after_p, vec![CourseElement::Fork(inner_fork.clone())]]);
    let mut repeated = f.cs("S1");
    for code in ["b", "c", "a"] {
        repeated.push(CourseElement::Fork(shared.clone()));
        repeated.extend(f.cs(code));
    }
    repeated.push(CourseElement::Fork(shared.clone()));
    repeated.push(CourseElement::Fork(shared.clone()));
    repeated.extend(f.cs("F1"));
    f.course("same-fork-many-times", repeated);

    let loop_branch = f.cs("lm");
    let looped_in_branch = f.loop_of("LM", vec![loop_branch]);
    let other_branch = f.cs("lg");
    let fork_with_loop = f.fork(vec![vec![looped_in_branch], other_branch]);
    let mut twice_through_a_loop = f.cs("S1");
    twice_through_a_loop.push(CourseElement::Fork(fork_with_loop.clone()));
    twice_through_a_loop.extend(f.cs("lh lg lh"));
    twice_through_a_loop.push(CourseElement::Fork(fork_with_loop));
    twice_through_a_loop.extend(f.cs("F1"));
    f.course("loop-in-a-branch-twice", twice_through_a_loop);

    let mut deeper: Option<omstr_model::forking::ForkID> = None;
    for level in (1..=4).rev() {
        let ga = f.cs(&format!("a{level}"));
        let gb = f.cs(&format!("b{level}"));
        let pass_a = f.fork(vec![vec![], ga]);
        let pass_b = f.fork(vec![vec![], gb]);
        let mut first = vec![CourseElement::Fork(pass_a)];
        let mut second = vec![CourseElement::Fork(pass_b)];
        if let Some(next) = &deeper {
            first.push(CourseElement::Fork(next.clone()));
            second.push(CourseElement::Fork(next.clone()));
        }
        deeper = Some(f.fork(vec![first, second]));
    }
    let mut nested = f.cs("S1");
    nested.push(CourseElement::Fork(deeper.expect("the outermost fork")));
    nested.extend(f.cs("F1"));
    f.course("nested-pass-through", nested);
    f.event
}

fn assert_same_walks(event: &Event, context: &str) {
    let Ok(catalog) = event.fork_catalog() else { return };
    for course in &event.courses {
        assert_eq!(
            leg_pairs(&course.elements, &catalog),
            plain_leg_pairs(&course.elements, &catalog),
            "{context} {}",
            course.name
        );
    }
}

#[test]
fn the_shortcut_walk_gives_the_same_pairs_as_the_plain_walk() {
    assert_same_walks(&hand_made_trees(), "hand-made");
    for case in relay_cases::relay_cases().cases {
        assert_same_walks(&case.event, &format!("seed {}", case.seed));
    }
    for scene in forking_scenes::scenes() {
        assert_same_walks(&scene.event, &scene.name);
    }
}

#[test]
fn the_hand_made_trees_cover_the_edge_cases_of_the_walk() {
    let event = hand_made_trees();
    let catalog = event.fork_catalog().unwrap();
    let walked = |name: &str| leg_pairs(&event.courses.iter().find(|course| course.name == name).unwrap().elements, &catalog).unwrap();
    assert_eq!(walked("empty-branch"), vec![pair("S1", "b"), pair("b", "a"), pair("b", "F1"), pair("a", "F1")]);
    assert!(walked("tails-overlap-inside").contains(&pair("e", "z")));
    assert_eq!(walked("starts-with-fork")[..2], [pair("c", "d"), pair("d", "a")]);
    assert!(walked("loop-in-a-branch-twice").contains(&pair("lh", "LM")));
}

#[test]
fn the_tree_walk_finds_every_pair_the_variations_use() {
    let event = sample("format-v8");
    let catalog = event.fork_catalog().unwrap();
    for course in &event.courses {
        let walked: BTreeSet<LegPair> = leg_pairs(&course.elements, &catalog).unwrap().into_iter().collect();
        let used: BTreeSet<LegPair> = event
            .variations_limited(course, 1000)
            .unwrap()
            .variations
            .iter()
            .filter_map(|variation| event.flattened(course, variation))
            .flat_map(|flat| {
                event
                    .legs_in_order(&flat)
                    .into_iter()
                    .map(|(from, to)| LegPair::new(from.control_id.clone(), to.control_id.clone()))
                    .collect::<Vec<_>>()
            })
            .collect();
        let expected = if used.is_empty() { main_line_pairs(&course.elements).into_iter().collect() } else { used };
        assert_eq!(walked, expected, "{}", course.name);
    }
}

fn version_eight(event: &Event, legs: &[Leg]) -> Vec<u8> {
    let mut object = encoded_object(event);
    let raw = event_of(&mut object);
    for course in array_of(raw, "courses").iter_mut() {
        course.as_object_mut().expect("a course object").remove("legs");
    }
    raw.insert("legs".to_string(), serde_json::to_value(legs).expect("encodable legs"));
    object.insert("formatVersion".to_string(), json!(8));
    bytes(&object)
}

fn id(raw: &str) -> ControlID {
    ControlID::new(raw)
}

fn control(placement: &str, control: &str) -> CourseElement {
    CourseElement::Control(CourseControl::new(CourseControlID::new(placement), id(control)))
}

fn course(name: &str, elements: Vec<CourseElement>) -> Course {
    let mut course = Course::new(CourseID::new(name), name, 10000);
    course.elements = elements;
    course
}

fn shaped() -> Leg {
    let mut leg = Leg::new(LegID::new("leg-ab"), id("a"), id("b"));
    leg.shape = vec![
        LegSegment { bend: Some(MapPoint { x: 50.0, y: 30.0 }), ..LegSegment::default() },
        LegSegment { control1: Some(MapPoint { x: 70.0, y: 40.0 }), control2: Some(MapPoint { x: 90.0, y: 20.0 }), bend: None },
    ];
    leg.gaps = vec![LegGap { start: 10.0, length: 3.0 }, LegGap { start: 40.0, length: 2.0 }];
    leg.marked_route = Some(MarkedSpan { from_bend: Some(0), to_bend: None });
    leg.length_measure = LengthMeasure::AlongPath;
    leg
}

fn leg(raw: &str, from: &str, to: &str) -> Leg {
    let mut leg = Leg::new(LegID::new(raw), id(from), id(to));
    leg.shape = vec![LegSegment { bend: Some(MapPoint { x: 1.0, y: 2.0 }), ..LegSegment::default() }, LegSegment::default()];
    leg
}

fn small_event() -> Event {
    let mut event = Event::new("E", 10000);
    event.controls = ["a", "b", "c", "d"]
        .iter()
        .enumerate()
        .map(|(offset, raw)| Control::new(id(raw), format!("{}", 31 + offset), ControlKind::Control, MapPoint { x: offset as f64 * 100.0, y: 0.0 }))
        .collect();
    let fork = Fork {
        id: ForkID::new("fork"),
        branches: vec![
            Branch { id: BranchID::new("fork-1"), elements: vec![control("fork-b", "b")] },
            Branch { id: BranchID::new("fork-2"), elements: vec![control("fork-d", "d")] },
        ],
    };
    event.set_fork(fork).unwrap();
    event.courses = vec![
        course("X", vec![control("x-a", "a"), control("x-b", "b"), control("x-c", "c"), control("x-d", "d")]),
        course("Y", vec![control("y-a", "a"), control("y-b", "b"), control("y-c", "c")]),
        course("F", vec![control("f-a", "a"), CourseElement::Fork(ForkID::new("fork")), control("f-c", "c")]),
    ];
    event
}

fn opened_course<'a>(event: &'a Event, name: &str) -> &'a Course {
    event.course(&CourseID::new(name)).expect("a course of the event")
}

fn leg_ids(course: &Course) -> Vec<&str> {
    course.legs.iter().map(|leg| leg.id.raw_value()).collect()
}

#[test]
fn every_course_using_a_pair_gets_the_same_shape_gaps_mark_and_measure() {
    let opened = ProjectFormat::decode(&version_eight(&small_event(), &[shaped()])).unwrap();
    for name in ["X", "Y", "F"] {
        assert_eq!(opened_course(&opened, name).leg(&id("a"), &id("b")), Some(&shaped()), "{name}");
    }
}

#[test]
fn a_reversed_pair_and_a_pair_no_course_uses_are_not_copied() {
    let opened = ProjectFormat::decode(&version_eight(&small_event(), &[leg("leg-ca", "c", "a"), leg("leg-cb", "c", "b"), leg("leg-da", "d", "a")])).unwrap();
    assert!(opened.courses.iter().all(|course| course.legs.is_empty()));
}

#[test]
fn a_pair_used_only_by_a_fork_branch_is_copied_to_that_course() {
    let opened = ProjectFormat::decode(&version_eight(&small_event(), &[leg("leg-dc", "d", "c"), leg("leg-cd", "c", "d")])).unwrap();
    assert_eq!(leg_ids(opened_course(&opened, "F")), ["leg-dc"]);
    assert_eq!(leg_ids(opened_course(&opened, "X")), ["leg-cd"]);
    assert!(opened_course(&opened, "Y").legs.is_empty());
}

#[test]
fn the_same_file_always_opens_to_the_same_event() {
    let data = version_eight(&small_event(), &[shaped(), leg("leg-dc", "d", "c")]);
    let first = ProjectFormat::decode(&data).unwrap();
    assert_eq!(ProjectFormat::decode(&data).unwrap(), first);
    assert_eq!(ProjectFormat::encode(&ProjectFormat::decode(&data).unwrap()).unwrap(), ProjectFormat::encode(&first).unwrap());
    assert_eq!(ProjectFormat::decode(&ProjectFormat::encode(&first).unwrap()).unwrap(), first);
}

#[test]
fn a_version_nine_course_without_legs_is_refused() {
    let mut object = encoded_object(&current_sample());
    let courses = array_of(event_of(&mut object), "courses");
    with_id(courses, "course-b").remove("legs");
    assert!(matches!(ProjectFormat::decode(&bytes(&object)), Err(ProjectFormatError::UndecodableEvent { .. })));
}

fn decode_within_ten_seconds(data: Vec<u8>) -> Result<Event, RecvTimeoutError> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(ProjectFormat::decode(&data).expect("a readable version 8 file"));
    });
    receiver.recv_timeout(Duration::from_secs(10))
}

fn deeply_shared(depth: usize) -> Event {
    let mut f = ForkFixture::new();
    let mut deeper: Option<ForkID> = None;
    for level in (1..=depth).rev() {
        let mut first = f.cs(&format!("a{level}"));
        let mut second = f.cs(&format!("b{level}"));
        if let Some(next) = &deeper {
            first.push(CourseElement::Fork(next.clone()));
            second.push(CourseElement::Fork(next.clone()));
        }
        deeper = Some(f.fork(vec![first, second]));
    }
    let elements = vec![f.c("S1"), CourseElement::Fork(deeper.expect("the outermost fork")), f.c("F1")];
    f.course("deep", elements);
    f.event
}

fn deeply_shared_pairs(depth: usize) -> BTreeSet<LegPair> {
    let mut pairs = BTreeSet::new();
    for first in ["a1", "b1"] {
        pairs.insert(pair("S1", first));
    }
    for level in 1..depth {
        for from in [format!("a{level}"), format!("b{level}")] {
            for to in [format!("a{}", level + 1), format!("b{}", level + 1)] {
                pairs.insert(pair(&from, &to));
            }
        }
    }
    for last in [format!("a{depth}"), format!("b{depth}")] {
        pairs.insert(pair(&last, "F1"));
    }
    pairs
}

fn nested_pass_through(depth: usize) -> Event {
    let mut f = ForkFixture::new();
    let mut deeper: Option<ForkID> = None;
    for level in (1..=depth).rev() {
        let only_a = f.cs(&format!("a{level}"));
        let only_b = f.cs(&format!("b{level}"));
        let pass_a = f.fork(vec![vec![], only_a]);
        let pass_b = f.fork(vec![vec![], only_b]);
        let mut first = vec![CourseElement::Fork(pass_a)];
        let mut second = vec![CourseElement::Fork(pass_b)];
        if let Some(next) = &deeper {
            first.push(CourseElement::Fork(next.clone()));
            second.push(CourseElement::Fork(next.clone()));
        }
        deeper = Some(f.fork(vec![first, second]));
    }
    let elements = vec![f.c("S1"), CourseElement::Fork(deeper.expect("the outermost fork")), f.c("F1")];
    f.course("nested", elements);
    f.event
}

fn nested_pass_through_pairs(depth: usize) -> BTreeSet<LegPair> {
    let mut pairs = BTreeSet::new();
    let mut before = vec!["S1".to_string()];
    for level in 1..=depth {
        for to in [format!("a{level}"), format!("b{level}")] {
            for from in &before {
                pairs.insert(pair(from, &to));
            }
        }
        before.extend([format!("a{level}"), format!("b{level}")]);
    }
    for from in &before {
        pairs.insert(pair(from, "F1"));
    }
    pairs
}

fn legs_for(pairs: &BTreeSet<LegPair>) -> Vec<Leg> {
    pairs.iter().map(|pair| leg(&format!("leg-{}-{}", pair.from, pair.to), pair.from.raw_value(), pair.to.raw_value())).collect()
}

fn opened_pairs(event: &Event) -> Vec<LegPair> {
    event.courses[0].legs.iter().map(|leg| LegPair::new(leg.from.clone(), leg.to.clone())).collect()
}

fn assert_opens_in_the_order_of_the_plain_walk(event: &Event, pairs: &BTreeSet<LegPair>) {
    let opened = ProjectFormat::decode(&version_eight(event, &legs_for(pairs))).unwrap();
    let plain = plain_leg_pairs(&event.courses[0].elements, &event.fork_catalog().unwrap()).unwrap();
    assert_eq!(plain.iter().cloned().collect::<BTreeSet<_>>(), *pairs);
    assert_eq!(opened_pairs(&opened), plain);
}

fn assert_opens_at_once_with(event: &Event, pairs: &BTreeSet<LegPair>) {
    let opened = decode_within_ten_seconds(version_eight(event, &legs_for(pairs))).expect("the migration ends within ten seconds");
    let found = opened_pairs(&opened);
    assert_eq!(found.len(), pairs.len());
    assert_eq!(found.into_iter().collect::<BTreeSet<_>>(), *pairs);
}

#[test]
fn a_version_eight_file_with_deeply_shared_forks_opens_at_once() {
    assert_eq!(deeply_shared_pairs(40).len(), 2 + 4 * 39 + 2);
    assert_opens_in_the_order_of_the_plain_walk(&deeply_shared(5), &deeply_shared_pairs(5));
    assert_opens_at_once_with(&deeply_shared(40), &deeply_shared_pairs(40));
}

#[test]
fn a_version_eight_file_with_nested_pass_through_forks_opens_at_once() {
    assert_eq!(nested_pass_through_pairs(40).len(), 2 * 40 * 40 + 81);
    assert_opens_in_the_order_of_the_plain_walk(&nested_pass_through(5), &nested_pass_through_pairs(5));
    assert_opens_at_once_with(&nested_pass_through(40), &nested_pass_through_pairs(40));
}

fn version_eight_object(path: &std::path::Path) -> serde_json::Map<String, Value> {
    let raw = object(&std::fs::read(project_json_path(path)).expect("a readable project"));
    let chain = MigrationChain {
        current_version: 8,
        migrations: ProjectFormat::migration_chain().migrations.into_iter().filter(|migration| migration.from < 8).collect(),
    };
    chain.upgrade(raw).expect("a project up to version 8")
}

fn shown_courses(course: &Course, event: &Event) -> Vec<Course> {
    if !course.has_forking_elements() {
        return vec![course.clone()];
    }
    let enumeration = event.variations(course).expect("valid forks");
    enumeration.variations.iter().filter_map(|variation| event.flattened(course, variation)).collect()
}

#[test]
#[ignore = "reads the real projects listed in OMSTR_UX6_PROJECTS"]
fn every_course_of_the_subjects_opens_with_the_legs_it_used_before() {
    let Some(paths) = environment_paths("OMSTR_UX6_PROJECTS") else { return };
    for (index, path) in paths.iter().enumerate() {
        let old = version_eight_object(path);
        let legs: Vec<Leg> = serde_json::from_value(old["event"].get("legs").cloned().unwrap_or(json!([]))).expect("version 8 legs");
        let event = ProjectFormat::decode(&std::fs::read(project_json_path(path)).unwrap()).unwrap_or_else(|error| panic!("project {index}: {error:?}"));
        let mut copied = 0;
        for course in &event.courses {
            for shown in shown_courses(course, &event) {
                for (from, to) in event.legs_in_order(&shown) {
                    let before = legs.iter().find(|leg| leg.from == from.control_id && leg.to == to.control_id);
                    assert_eq!(course.leg(&from.control_id, &to.control_id), before, "project {index} {}", course.name);
                }
            }
            copied += course.legs.len();
        }
        let used: HashSet<&LegID> = event.courses.iter().flat_map(|course| course.legs.iter().map(|leg| &leg.id)).collect();
        let dropped = legs.iter().filter(|leg| !used.contains(&leg.id)).count();
        println!("ux6 migration project {index}: {} legs in version 8, {copied} copied into courses, {dropped} dropped", legs.len());
        let archive = ProjectArchive::write(&event, &BTreeMap::new()).unwrap();
        assert_eq!(ProjectArchive::read(&archive).unwrap().event, event, "project {index}");
    }
}
