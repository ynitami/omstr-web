mod support;
#[path = "support/fork_fixture.rs"]
mod fork_fixture;
#[path = "support/forking_scenes.rs"]
mod forking_scenes;
#[path = "support/relay_cases.rs"]
mod relay_cases;

use std::collections::{BTreeSet, HashSet};

use fork_fixture::ForkFixture;
use omstr_model::event::{ControlID, CourseElement, Event};
use omstr_model::forking::{ForkCatalog, ForkingError};
use omstr_model::leg_pairs::{leg_pairs, main_line_pairs, LegPair};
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
