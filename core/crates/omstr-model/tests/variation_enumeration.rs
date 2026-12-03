#[path = "support/fork_fixture.rs"]
mod fork_fixture;

use std::collections::{HashMap, VecDeque};

use fork_fixture::ForkFixture;
use omstr_model::event::{CourseElement, CourseID, Event};
use omstr_model::forking::{BranchID, ForkCatalog, ForkID, LoopID};
use omstr_model::variations::{ForkChoice, LoopOrder, Variation};

fn recursive_permutations<T: Clone>(items: &[T]) -> Vec<Vec<T>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    (0..items.len())
        .flat_map(|index| {
            let mut others = items.to_vec();
            let head = others.remove(index);
            recursive_permutations(&others).into_iter().map(move |tail| {
                let mut order = vec![head.clone()];
                order.extend(tail);
                order
            })
        })
        .collect()
}

#[derive(Clone, Default)]
struct State {
    chosen: HashMap<ForkID, BranchID>,
    choices: Vec<ForkChoice>,
    orders: HashMap<LoopID, Vec<BranchID>>,
    order_list: Vec<LoopOrder>,
}

struct Reference<'a> {
    catalog: &'a ForkCatalog,
    limit: usize,
    found: Vec<Variation>,
    truncated: bool,
}

impl Reference<'_> {
    fn expand(&mut self, mut remaining: VecDeque<CourseElement>, state: State) -> bool {
        let Some(first) = remaining.pop_front() else {
            if self.found.len() == self.limit {
                self.truncated = true;
                return false;
            }
            self.found.push(Variation { choices: state.choices, loop_orders: state.order_list });
            return true;
        };
        match first {
            CourseElement::Control(_) => self.expand(remaining, state),
            CourseElement::Fork(id) => {
                let Some(fork) = self.catalog.get(&id) else { return true };
                if let Some(branch) = state.chosen.get(&id).and_then(|known| fork.branch(known)) {
                    return self.expand(prepended(&branch.elements, &remaining), state);
                }
                for branch in &fork.branches {
                    let mut chosen = state.clone();
                    chosen.chosen.insert(id.clone(), branch.id.clone());
                    chosen.choices.push(ForkChoice { fork: id.clone(), branch: branch.id.clone() });
                    if !self.expand(prepended(&branch.elements, &remaining), chosen) {
                        return false;
                    }
                }
                true
            }
            CourseElement::Loop(found) => {
                let ids: Vec<BranchID> = found.branches.iter().map(|branch| branch.id.clone()).collect();
                let candidates = match state.orders.get(&found.id) {
                    Some(known) => vec![known.clone()],
                    None => recursive_permutations(&ids),
                };
                for order in candidates {
                    let mut ordered = state.clone();
                    if !ordered.orders.contains_key(&found.id) {
                        ordered.orders.insert(found.id.clone(), order.clone());
                        ordered.order_list.push(LoopOrder { loop_id: found.id.clone(), branches: order.clone() });
                    }
                    let body: Vec<CourseElement> =
                        order.iter().flat_map(|id| found.branch(id).map(|branch| branch.elements.clone()).unwrap_or_default()).collect();
                    if !self.expand(prepended(&body, &remaining), ordered) {
                        return false;
                    }
                }
                true
            }
        }
    }
}

fn prepended(front: &[CourseElement], rest: &VecDeque<CourseElement>) -> VecDeque<CourseElement> {
    front.iter().cloned().chain(rest.iter().cloned()).collect()
}

fn reference_variations(event: &Event, course: &CourseID, limit: usize) -> (Vec<Variation>, bool) {
    let catalog = event.fork_catalog().expect("valid forks");
    let mut reference = Reference { catalog: &catalog, limit, found: Vec::new(), truncated: false };
    let elements = event.course(course).expect("a course").elements.iter().cloned().collect();
    reference.expand(elements, State::default());
    (reference.found, reference.truncated)
}

fn count_within_ten_seconds(f: ForkFixture, course: CourseID) -> Result<(usize, bool), std::sync::mpsc::RecvTimeoutError> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let enumeration = f.event.variations(f.course_named(&course)).expect("valid forks");
        let _ = sender.send((enumeration.variations.len(), enumeration.is_truncated));
    });
    receiver.recv_timeout(std::time::Duration::from_secs(10))
}

fn mixed_course() -> (ForkFixture, CourseID) {
    let mut f = ForkFixture::new();
    let branches = vec![f.cs("31"), f.cs("32"), vec![]];
    let inner = f.fork(branches);
    let looped = vec![
        vec![f.c("41"), CourseElement::Fork(inner.clone())],
        f.cs("42"),
        vec![f.c("43"), CourseElement::Fork(inner.clone()), f.c("44")],
        f.cs("45 46"),
    ];
    let around = f.loop_of("40", looped);
    let branches = vec![vec![f.c("51"), around], f.cs("52"), vec![CourseElement::Fork(inner)]];
    let outer = f.fork(branches);
    let looped = vec![f.cs("61"), vec![CourseElement::Fork(outer.clone())]];
    let elements = vec![f.c("S1"), CourseElement::Fork(outer), f.c("33"), f.loop_of("60", looped), f.c("F1")];
    let course = f.course("Mixed", elements);
    (f, course)
}

#[test]
fn loop_orders_come_in_the_order_of_the_recursive_permutations() {
    let mut f = ForkFixture::new();
    let looped = vec![f.cs("41"), f.cs("42"), f.cs("43"), f.cs("44")];
    let elements = vec![f.c("S1"), f.loop_of("40", looped), f.c("F1")];
    let course = f.course("Four", elements);
    let enumeration = f.event.variations(f.course_named(&course)).expect("valid forks");
    let orders: Vec<Vec<BranchID>> = enumeration.variations.iter().map(|variation| variation.loop_orders[0].branches.clone()).collect();
    let ids: Vec<BranchID> = (1..=4).map(|index| BranchID::new(format!("loop1-{index}"))).collect();
    assert_eq!(orders, recursive_permutations(&ids));
}

#[test]
fn enumeration_gives_the_same_variations_as_the_recursive_expansion_at_every_limit() {
    let (f, course) = mixed_course();
    let (all, truncated) = reference_variations(&f.event, &course, usize::MAX);
    assert!(!truncated);
    assert!(all.len() > 20, "{}", all.len());
    for limit in [0, 1, 7, all.len() - 1, all.len(), all.len() + 1] {
        let enumeration = f.event.variations_limited(f.course_named(&course), limit).expect("valid forks");
        assert_eq!((enumeration.variations, enumeration.is_truncated), reference_variations(&f.event, &course, limit), "{limit}");
    }
}

#[test]
fn a_deep_course_ending_in_a_fork_without_branches_has_no_variations_and_is_not_truncated() {
    let mut f = ForkFixture::new();
    let mut elements = vec![f.c("S1")];
    for index in 0..40 {
        let branches = vec![f.cs(&format!("{}", 100 + 2 * index)), f.cs(&format!("{}", 101 + 2 * index))];
        elements.push(CourseElement::Fork(f.fork(branches)));
    }
    elements.push(CourseElement::Fork(f.fork(vec![])));
    elements.push(f.c("F1"));
    let course = f.course("Dead end", elements);
    assert_eq!(count_within_ten_seconds(f, course), Ok((0, false)));
}

fn assert_same_as_the_recursive_expansion(f: &ForkFixture, course: &CourseID, limits: &[usize]) {
    for &limit in limits {
        let enumeration = f.event.variations_limited(f.course_named(course), limit).expect("valid forks");
        assert_eq!((enumeration.variations, enumeration.is_truncated), reference_variations(&f.event, course, limit), "{course:?} {limit}");
    }
}

#[test]
fn branches_that_cannot_finish_are_skipped_only_where_they_are_at_every_limit() {
    let mut f = ForkFixture::new();
    let dead = f.fork(vec![]);
    let branches = vec![f.cs("44"), vec![f.c("45"), CourseElement::Fork(dead.clone())], f.cs("46")];
    let inner = f.fork(branches);
    let branches = vec![vec![f.c("41"), CourseElement::Fork(dead.clone())], f.cs("42"), vec![f.c("43"), CourseElement::Fork(inner)]];
    let outer = f.fork(branches);
    let branches = vec![f.cs("71"), vec![f.c("72"), CourseElement::Fork(dead)]];
    let partly = f.fork(branches);
    let looped = vec![f.cs("51"), vec![f.c("52"), CourseElement::Fork(partly)], f.cs("53")];
    let elements = vec![f.c("S1"), CourseElement::Fork(outer), f.loop_of("50", looped), f.c("F1")];
    let course = f.course("Partly dead", elements);
    let (all, truncated) = reference_variations(&f.event, &course, usize::MAX);
    assert!(!truncated);
    assert_eq!(all.len(), 18);
    assert_same_as_the_recursive_expansion(&f, &course, &[0, 1, 7, all.len() - 1, all.len(), all.len() + 1]);
}

#[test]
fn a_loop_branch_that_cannot_finish_leaves_no_variations_at_every_limit() {
    let mut f = ForkFixture::new();
    let dead = f.fork(vec![]);
    let branches = vec![f.cs("61"), f.cs("62")];
    let before = f.fork(branches);
    let looped = vec![f.cs("71"), vec![f.c("72"), CourseElement::Fork(dead)], f.cs("73")];
    let elements = vec![f.c("S1"), CourseElement::Fork(before.clone()), f.loop_of("70", looped), f.c("F1")];
    let without_branches = f.course("Dead loop branch", elements);
    let looped = vec![f.cs("81"), vec![f.c("82"), CourseElement::Fork(ForkID::new("missing"))]];
    let elements = vec![f.c("S1"), CourseElement::Fork(before), f.loop_of("80", looped), f.c("F1")];
    let unknown = f.course("Unknown fork in a loop branch", elements);
    for course in [without_branches, unknown] {
        assert_eq!(reference_variations(&f.event, &course, usize::MAX), (vec![], false));
        assert_same_as_the_recursive_expansion(&f, &course, &[0, 1, 7]);
    }
}

#[test]
fn a_deep_course_with_a_loop_branch_that_cannot_finish_ends_at_once() {
    let mut f = ForkFixture::new();
    let mut elements = vec![f.c("S1")];
    for index in 0..40 {
        let branches = vec![f.cs(&format!("{}", 100 + 2 * index)), f.cs(&format!("{}", 101 + 2 * index))];
        elements.push(CourseElement::Fork(f.fork(branches)));
    }
    let dead = f.fork(vec![]);
    let looped = vec![f.cs("71"), vec![CourseElement::Fork(dead)]];
    elements.push(f.loop_of("70", looped));
    elements.push(f.c("F1"));
    let course = f.course("Dead loop at the end", elements);
    assert_eq!(count_within_ten_seconds(f, course), Ok((0, false)));
}
