mod support;

use omstr_edit::class_editing::{
    add_class, assign_class, delete_class, move_competitor, move_team, rename_class, set_competitor_count, set_relay_leg, set_relay_leg_count,
    set_team_count,
};
use omstr_edit::event_editing::{add_course, delete_course, EditError};
use omstr_model::competition_class::CompetitionClassID;
use omstr_model::event::{CourseID, Event};
use omstr_model::relay::{CompetitorAssignment, CompetitorID, TeamLegAssignment};
use omstr_model::variations::Variation;
use support::ids;

struct Subject {
    event: Event,
    long: CourseID,
    short: CourseID,
}

impl Subject {
    fn new() -> Subject {
        let mut event = Event::new("E", 10000);
        let long = add_course(&mut event, "Long", 10000, &mut ids);
        let short = add_course(&mut event, "Short", 10000, &mut ids);
        Subject { event, long, short }
    }

    fn class(&mut self, name: &str, course: Option<&CourseID>) -> CompetitionClassID {
        add_class(&mut self.event, name, course, &mut ids).unwrap()
    }
}

fn leg_courses(event: &Event, id: &CompetitionClassID) -> Option<Vec<Option<CourseID>>> {
    event.competition_class(id)?.relay_legs.as_ref().map(|legs| legs.iter().map(|leg| leg.course_id.clone()).collect())
}

#[test]
fn one_course_can_carry_several_classes_and_each_class_has_one_course() {
    let mut s = Subject::new();
    let long = s.long.clone();
    let m21 = s.class("M21E", Some(&long));
    let w21 = s.class("W21E", Some(&long));
    assert_eq!(s.event.class_names_of(&long), vec!["M21E", "W21E"]);
    assign_class(&mut s.event, &w21, Some(&s.short.clone())).unwrap();
    assert_eq!(s.event.class_names_of(&long), vec!["M21E"]);
    assert_eq!(s.event.class_names_of(&s.short), vec!["W21E"]);
    assign_class(&mut s.event, &m21, None).unwrap();
    assert_eq!(s.event.class_names_of(&long), Vec::<&str>::new());
}

#[test]
fn renaming_trims_the_name_and_refuses_empty_or_duplicate_names() {
    let mut s = Subject::new();
    let id = s.class(" M21A ", None);
    assert_eq!(s.event.competition_class(&id).unwrap().name, "M21A");
    rename_class(&mut s.event, &id, "M20A").unwrap();
    assert_eq!(s.event.competition_class(&id).unwrap().name, "M20A");
    s.class("W21A", None);
    assert_eq!(rename_class(&mut s.event, &id, "W21A"), Err(EditError::DuplicateClassName("W21A".to_string())));
    assert_eq!(add_class(&mut s.event, "  ", None, &mut ids), Err(EditError::EmptyClassName));
    assert_eq!(rename_class(&mut s.event, &id, "M20A"), Ok(()));
}

#[test]
fn deleting_a_class_or_its_course_leaves_the_rest_alone() {
    let mut s = Subject::new();
    let long = s.long.clone();
    let a = s.class("A", Some(&long));
    let b = s.class("B", Some(&long));
    delete_class(&mut s.event, &a).unwrap();
    assert_eq!(s.event.classes.iter().map(|class| class.id.clone()).collect::<Vec<_>>(), vec![b.clone()]);
    delete_course(&mut s.event, &long);
    assert_eq!(s.event.classes.iter().map(|class| class.name.as_str()).collect::<Vec<_>>(), vec!["B"]);
    assert_eq!(s.event.competition_class(&b).unwrap().course_id, None);
}

#[test]
fn unknown_classes_and_courses_are_refused() {
    let mut s = Subject::new();
    assert_eq!(add_class(&mut s.event, "X", Some(&CourseID::new("missing")), &mut ids), Err(EditError::NoSuchCourse));
    assert_eq!(delete_class(&mut s.event, &CompetitionClassID::new("missing")), Err(EditError::NoSuchClass));
}

#[test]
fn a_relay_class_gets_legs_seeded_from_its_course_and_can_go_back_to_individual() {
    let mut s = Subject::new();
    let (long, short) = (s.long.clone(), s.short.clone());
    let id = s.class("Relay", Some(&long));
    set_relay_leg_count(&mut s.event, 3, &id).unwrap();
    assert_eq!(leg_courses(&s.event, &id), Some(vec![Some(long.clone()), Some(long.clone()), Some(long.clone())]));
    assert_eq!(s.event.competition_class(&id).unwrap().course_id, None);
    set_relay_leg(&mut s.event, 2, &id, Some(&short)).unwrap();
    assert_eq!(leg_courses(&s.event, &id), Some(vec![Some(long.clone()), Some(short.clone()), Some(long.clone())]));
    assert!(set_relay_leg(&mut s.event, 4, &id, Some(&short)).is_err());
    set_relay_leg_count(&mut s.event, 2, &id).unwrap();
    assert_eq!(s.event.competition_class(&id).unwrap().relay_legs.as_ref().map(Vec::len), Some(2));
    set_relay_leg_count(&mut s.event, 0, &id).unwrap();
    assert_eq!(s.event.competition_class(&id).unwrap().relay_legs, None);
    assert_eq!(s.event.competition_class(&id).unwrap().course_id, Some(long));
}

#[test]
fn shortening_a_relay_drops_assignments_of_removed_legs_and_going_individual_drops_teams() {
    let mut s = Subject::new();
    let long = s.long.clone();
    let id = s.class("Relay", Some(&long));
    set_relay_leg_count(&mut s.event, 3, &id).unwrap();
    set_team_count(&mut s.event, 2, &id, &mut ids);
    let teams: Vec<_> = s.event.teams_of(&id).into_iter().map(|team| team.id.clone()).collect();
    s.event.assignments.team_legs = teams
        .iter()
        .flat_map(|team| (1..=3).map(|leg| TeamLegAssignment { team: team.clone(), leg, course: long.clone(), variation: Variation::default() }))
        .collect();
    set_relay_leg_count(&mut s.event, 2, &id).unwrap();
    assert_eq!(s.event.assignments.team_legs.iter().map(|assignment| assignment.leg).max(), Some(2));
    set_relay_leg_count(&mut s.event, 0, &id).unwrap();
    assert!(s.event.teams_of(&id).is_empty());
    assert!(s.event.assignments.team_legs.is_empty());
}

#[test]
fn team_and_competitor_counts_grow_and_shrink_from_the_end() {
    let mut s = Subject::new();
    let long = s.long.clone();
    let relay = s.class("Relay", Some(&long));
    set_relay_leg_count(&mut s.event, 2, &relay).unwrap();
    set_team_count(&mut s.event, 3, &relay, &mut ids);
    assert_eq!(s.event.teams_of(&relay).iter().map(|team| team.number).collect::<Vec<_>>(), vec![1, 2, 3]);
    set_team_count(&mut s.event, 1, &relay, &mut ids);
    assert_eq!(s.event.teams_of(&relay).iter().map(|team| team.number).collect::<Vec<_>>(), vec![1]);
    let individual = s.class("M21", Some(&long));
    set_competitor_count(&mut s.event, 4, &individual, &mut ids);
    s.event.assignments.competitors = s
        .event
        .competitors_of(&individual)
        .iter()
        .map(|found| CompetitorAssignment { competitor: found.id.clone(), course: long.clone(), variation: Variation::default() })
        .collect();
    set_competitor_count(&mut s.event, 2, &individual, &mut ids);
    assert_eq!(s.event.competitors_of(&individual).iter().map(|found| found.name.clone()).collect::<Vec<_>>(), vec!["競技者 1", "競技者 2"]);
    assert_eq!(s.event.assignments.competitors.len(), 2);
}

#[test]
fn moving_a_team_or_competitor_renumbers_it_and_drops_its_assignment() {
    let mut s = Subject::new();
    let (long, short) = (s.long.clone(), s.short.clone());
    let first = s.class("R1", Some(&long));
    let second = s.class("R2", Some(&long));
    for id in [&first, &second] {
        set_relay_leg_count(&mut s.event, 2, id).unwrap();
        set_team_count(&mut s.event, 2, id, &mut ids);
    }
    let moved = s.event.teams_of(&first)[0].id.clone();
    s.event.assignments.team_legs = vec![TeamLegAssignment { team: moved.clone(), leg: 1, course: long.clone(), variation: Variation::default() }];
    move_team(&mut s.event, &moved, &second).unwrap();
    assert_eq!(s.event.team(&moved).unwrap().class_id, second);
    assert_eq!(s.event.team(&moved).unwrap().number, 3);
    assert!(s.event.assignments.team_legs.is_empty());

    let m21 = s.class("M21", Some(&long));
    let m35 = s.class("M35", Some(&short));
    set_competitor_count(&mut s.event, 1, &m21, &mut ids);
    let person = s.event.competitors_of(&m21)[0].id.clone();
    s.event.assignments.competitors = vec![CompetitorAssignment { competitor: person.clone(), course: long.clone(), variation: Variation::default() }];
    move_competitor(&mut s.event, &person, &m35).unwrap();
    assert_eq!(s.event.competitor(&person).unwrap().class_id, m35);
    assert!(s.event.assignments.competitors.is_empty());
    assert!(move_competitor(&mut s.event, &CompetitorID::new("missing"), &m35).is_err());
}

#[test]
fn deleting_a_class_takes_its_teams_and_competitors_with_it() {
    let mut s = Subject::new();
    let long = s.long.clone();
    let relay = s.class("Relay", Some(&long));
    set_relay_leg_count(&mut s.event, 2, &relay).unwrap();
    set_team_count(&mut s.event, 2, &relay, &mut ids);
    let individual = s.class("M21", Some(&long));
    set_competitor_count(&mut s.event, 3, &individual, &mut ids);
    delete_class(&mut s.event, &relay).unwrap();
    delete_class(&mut s.event, &individual).unwrap();
    assert!(s.event.teams.is_empty());
    assert!(s.event.competitors.is_empty());
}

#[test]
fn class_names_equal_under_canonical_equivalence_are_the_same_name_and_the_input_is_kept_as_typed() {
    let mut s = Subject::new();
    let composed = "\u{00E9}";
    let decomposed = "e\u{0301}";
    let id = s.class(&format!(" {decomposed}\u{3000}"), None);
    assert_eq!(s.event.competition_class(&id).unwrap().name, decomposed);
    assert_eq!(add_class(&mut s.event, composed, None, &mut ids), Err(EditError::DuplicateClassName(composed.to_string())));
    let other = s.class("Z", None);
    assert_eq!(rename_class(&mut s.event, &other, decomposed), Err(EditError::DuplicateClassName(decomposed.to_string())));
    rename_class(&mut s.event, &id, composed).unwrap();
    assert_eq!(s.event.competition_class(&id).unwrap().name, composed);
    assert_eq!(add_class(&mut s.event, "\n\u{2029}", None, &mut ids), Err(EditError::EmptyClassName));
}
