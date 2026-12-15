use std::collections::HashMap;
use std::fmt;

use omstr_model::competition_class::{CompetitionClass, CompetitionClassID};
use omstr_model::event::{Course, CourseControl, CourseControlID, CourseElement, CourseID, CourseKind, Event};
use omstr_model::forking::{Branch, BranchID, Fork, ForkID, ForkingLimits, Loop, LoopID};
use omstr_model::project_format::ProjectFormat;
use omstr_model::relay::{Assignments, RelayLeg};
use omstr_model::text::is_whitespace_without_newlines;
use unicode_normalization::UnicodeNormalization;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelaySpecificationError {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for RelaySpecificationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for RelaySpecificationError {}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Definition {
    line: usize,
    name: String,
    branches: Vec<Vec<String>>,
    center: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CourseDefinition {
    line: usize,
    name: String,
    tokens: Vec<String>,
    kind: CourseKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MassStartDefinition {
    line: usize,
    name: String,
    course: String,
    competitors: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RelayDefinition {
    line: usize,
    name: String,
    legs: Vec<String>,
    teams: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Template {
    line: usize,
    name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RelaySpecification {
    print_like: Option<Template>,
    forks: Vec<Definition>,
    loops: Vec<Definition>,
    courses: Vec<CourseDefinition>,
    relays: Vec<RelayDefinition>,
    mass_starts: Vec<MassStartDefinition>,
}

fn is_newline(c: char) -> bool {
    matches!(c, '\u{000A}'..='\u{000D}' | '\u{0085}' | '\u{2028}' | '\u{2029}')
}

fn canonical(text: &str) -> String {
    text.nfc().collect()
}

fn same(a: &str, b: &str) -> bool {
    canonical(a) == canonical(b)
}

fn count_of(word: &str) -> Option<usize> {
    word.parse::<i64>().ok().filter(|count| *count >= 0).and_then(|count| usize::try_from(count).ok())
}

impl RelaySpecification {
    pub fn parse(text: &str) -> Result<RelaySpecification, RelaySpecificationError> {
        let mut result = RelaySpecification::default();
        for (index, raw) in text.split(is_newline).enumerate() {
            let number = index + 1;
            let line = raw.split('#').next().unwrap_or("").trim_matches(is_whitespace_without_newlines);
            if line.is_empty() {
                continue;
            }
            let fail = |message: &str| RelaySpecificationError { line: number, message: message.to_string() };
            let words: Vec<&str> = line.split(' ').filter(|word| !word.is_empty()).collect();
            let Some(&head_word) = words.first() else { continue };
            match head_word {
                "print-like" => {
                    if words.len() != 2 {
                        return Err(fail("expected: print-like COURSE"));
                    }
                    result.print_like = Some(Template { line: number, name: words[1].to_string() });
                }
                "fork" | "loop" | "course" | "individual-course" => {
                    let equals = words.iter().position(|word| *word == "=").filter(|equals| *equals >= 2);
                    let Some(equals) = equals else { return Err(fail(&format!("expected: {head_word} NAME ... = ..."))) };
                    let head: Vec<&str> = words[1..equals].to_vec();
                    let body: Vec<&str> = words[equals + 1..].to_vec();
                    let branches: Vec<Vec<String>> =
                        body.split(|word| *word == "|").map(|branch| branch.iter().map(|word| word.to_string()).collect()).collect();
                    if head_word == "course" || head_word == "individual-course" {
                        if head.len() != 1 || branches.len() != 1 || body.is_empty() {
                            return Err(fail(&format!("expected: {head_word} NAME = ELEMENTS")));
                        }
                        result.courses.push(CourseDefinition {
                            line: number,
                            name: head[0].to_string(),
                            tokens: body.iter().map(|word| word.to_string()).collect(),
                            kind: if head_word == "course" { CourseKind::RelayLeg } else { CourseKind::Individual },
                        });
                    } else if head_word == "fork" {
                        if head.len() != 1 {
                            return Err(fail("expected: fork NAME = BRANCH | BRANCH ..."));
                        }
                        result.forks.push(Definition { line: number, name: head[0].to_string(), branches, center: None });
                    } else {
                        if head.len() != 3 || head[1] != "at" {
                            return Err(fail("expected: loop NAME at CONTROL = BRANCH | BRANCH ..."));
                        }
                        result.loops.push(Definition { line: number, name: head[0].to_string(), branches, center: Some(head[2].to_string()) });
                    }
                }
                "relay" => {
                    let legs = words.iter().position(|word| *word == "legs");
                    let teams = words.iter().position(|word| *word == "teams");
                    let parsed = match (legs, teams) {
                        (Some(2), Some(teams)) if teams > 3 && teams + 2 == words.len() => count_of(words[teams + 1]).map(|count| (teams, count)),
                        _ => None,
                    };
                    let Some((teams, count)) = parsed else { return Err(fail("expected: relay NAME legs COURSE ... teams COUNT")) };
                    result.relays.push(RelayDefinition {
                        line: number,
                        name: words[1].to_string(),
                        legs: words[3..teams].iter().map(|word| word.to_string()).collect(),
                        teams: count,
                    });
                }
                "mass" => {
                    let count = if words.len() == 6 && words[2] == "course" && words[4] == "competitors" { count_of(words[5]) } else { None };
                    let Some(count) = count else { return Err(fail("expected: mass NAME course COURSE competitors COUNT")) };
                    result.mass_starts.push(MassStartDefinition {
                        line: number,
                        name: words[1].to_string(),
                        course: words[3].to_string(),
                        competitors: count,
                    });
                }
                other => return Err(fail(&format!("unknown statement {other}"))),
            }
        }
        Ok(result)
    }

    pub fn build(&self, base: &Event, random_bytes: &mut impl FnMut() -> [u8; 16]) -> Result<Event, RelaySpecificationError> {
        let mut event = base.clone();
        event.courses = Vec::new();
        event.sheets = Vec::new();
        event.classes = Vec::new();
        event.teams = Vec::new();
        event.competitors = Vec::new();
        event.assignments = Assignments::default();
        let removable: Vec<ForkID> = event.fork_catalog().map(|catalog| catalog.outer_first().to_vec()).unwrap_or_default();
        for id in removable {
            let _ = event.remove_fork(&id);
        }
        let template = match &self.print_like {
            Some(wanted) => Some(
                base.courses
                    .iter()
                    .find(|course| same(&course.name, &wanted.name))
                    .ok_or_else(|| RelaySpecificationError { line: wanted.line, message: format!("no course named {} in the project", wanted.name) })?,
            ),
            None => None,
        };
        let mut builder = ElementBuilder {
            event,
            forks: first_by_name(&self.forks),
            loops: first_by_name(&self.loops),
            placements: 0,
        };
        for fork in &self.forks {
            let mut branches = Vec::new();
            for (index, tokens) in fork.branches.iter().enumerate() {
                let elements = builder.elements(tokens, fork.line, &fork.name, 0)?;
                branches.push(Branch { id: BranchID::new(format!("{}-{}", fork.name, index + 1)), elements });
            }
            builder
                .event
                .set_fork(Fork { id: ForkID::new(fork.name.clone()), branches })
                .map_err(|error| RelaySpecificationError { line: fork.line, message: error.message() })?;
            let too_deep = builder.event.fork_catalog().is_ok_and(|catalog| catalog.nesting_depth() > ProjectFormat::DEEPEST_FORK_NESTING);
            if too_deep {
                return Err(RelaySpecificationError {
                    line: fork.line,
                    message: "分岐の入れ子が 100 段を超えるので、この操作はできません".to_string(),
                });
            }
        }
        for definition in &self.courses {
            let mut course = Course::new(
                CourseID::new(definition.name.clone()),
                definition.name.clone(),
                template.map_or(base.map_scale, |found| found.print_scale),
            );
            course.kind = definition.kind;
            course.print_area = template.and_then(|found| found.print_area);
            course.symbol_size_percent = template.map_or(course.symbol_size_percent, |found| found.symbol_size_percent);
            course.elements = builder.elements(&definition.tokens, definition.line, &definition.name, 0)?;
            builder.event.courses.push(course);
        }
        for relay in &self.relays {
            let mut legs = Vec::new();
            for name in &relay.legs {
                if !builder.event.courses.iter().any(|course| same(&course.name, name)) {
                    return Err(RelaySpecificationError { line: relay.line, message: format!("no course named {name} in this specification") });
                }
                legs.push(RelayLeg { course_id: Some(CourseID::new(name.clone())) });
            }
            let id = CompetitionClassID::new(relay.name.clone());
            builder.event.classes.push(CompetitionClass { id: id.clone(), name: relay.name.clone(), course_id: None, relay_legs: Some(legs) });
            builder.event.add_teams(relay.teams, &id, 1, random_bytes);
        }
        for mass in &self.mass_starts {
            if !builder.event.courses.iter().any(|course| same(&course.name, &mass.course)) {
                return Err(RelaySpecificationError { line: mass.line, message: format!("no course named {} in this specification", mass.course) });
            }
            let id = CompetitionClassID::new(mass.name.clone());
            builder.event.classes.push(CompetitionClass {
                id: id.clone(),
                name: mass.name.clone(),
                course_id: Some(CourseID::new(mass.course.clone())),
                relay_legs: None,
            });
            builder.event.add_competitors(mass.competitors, &id, None, random_bytes);
        }
        Ok(builder.event)
    }
}

fn first_by_name(definitions: &[Definition]) -> HashMap<String, Definition> {
    let mut by_name: HashMap<String, Definition> = HashMap::new();
    for definition in definitions {
        by_name.entry(canonical(&definition.name)).or_insert_with(|| definition.clone());
    }
    by_name
}

struct ElementBuilder {
    event: Event,
    forks: HashMap<String, Definition>,
    loops: HashMap<String, Definition>,
    placements: usize,
}

impl ElementBuilder {
    fn place(&mut self, code: &str, line: usize, scope: &str) -> Result<CourseControl, RelaySpecificationError> {
        let control = self
            .event
            .controls
            .iter()
            .find(|control| same(&control.code, code))
            .ok_or_else(|| RelaySpecificationError { line, message: format!("no control with code {code} in the project") })?;
        let control_id = control.id.clone();
        self.placements += 1;
        Ok(CourseControl::new(CourseControlID::new(format!("{scope}-{}", self.placements)), control_id))
    }

    fn elements(&mut self, tokens: &[String], line: usize, scope: &str, depth: usize) -> Result<Vec<CourseElement>, RelaySpecificationError> {
        if depth > ForkingLimits::NESTING_DEPTH + 1 {
            return Err(RelaySpecificationError { line, message: "loops nest too deeply".to_string() });
        }
        let mut elements = Vec::new();
        for token in tokens {
            if let Some(name) = token.strip_prefix('@') {
                if !self.forks.contains_key(&canonical(name)) {
                    return Err(RelaySpecificationError { line, message: format!("no fork named {name}") });
                }
                elements.push(CourseElement::Fork(ForkID::new(name)));
                continue;
            }
            if let Some(name) = token.strip_prefix('%') {
                let found = self.loops.get(&canonical(name)).cloned();
                let Some((definition, center)) = found.and_then(|definition| definition.center.clone().map(|center| (definition, center))) else {
                    return Err(RelaySpecificationError { line, message: format!("no loop named {name}") });
                };
                let mut branches = Vec::new();
                for (index, inner) in definition.branches.iter().enumerate() {
                    let nested = self.elements(inner, definition.line, scope, depth + 1)?;
                    branches.push(Branch { id: BranchID::new(format!("{name}-{}", index + 1)), elements: nested });
                }
                let placed = self.place(&center, definition.line, scope)?;
                elements.push(CourseElement::Loop(Loop { id: LoopID::new(name), center: placed, branches }));
                continue;
            }
            elements.push(CourseElement::Control(self.place(token, line, scope)?));
        }
        Ok(elements)
    }
}
