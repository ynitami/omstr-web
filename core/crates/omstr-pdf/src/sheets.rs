use omstr_export::class_label::{class_names, label_text_for, team_leg_text};
use omstr_model::competition_class::{CompetitionClass, CompetitionClassID};
use omstr_model::course_layout::{CourseLayout, CourseLayoutError};
use omstr_model::event::{Course, Event};
use omstr_model::fork_overview::OverviewLayoutError;
use omstr_model::forking::ForkingLimits;
use omstr_model::relay::Team;
use omstr_model::sheet::SheetName;
use omstr_model::variations::VariationSummary;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SheetError {
    Layout(CourseLayoutError),
    Overview(OverviewLayoutError),
}

impl From<CourseLayoutError> for SheetError {
    fn from(error: CourseLayoutError) -> SheetError {
        SheetError::Layout(error)
    }
}

impl From<OverviewLayoutError> for SheetError {
    fn from(error: OverviewLayoutError) -> SheetError {
        SheetError::Overview(error)
    }
}

#[derive(Clone, Debug)]
pub struct MapSheet {
    pub title: String,
    pub layout: CourseLayout<'static>,
    pub label: Option<String>,
}

#[derive(Clone, Debug)]
pub struct TeamLegPage {
    pub sheet: MapSheet,
    pub team: Team,
    pub leg: i64,
    pub summary: VariationSummary,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MapSheetNotice {
    InvalidForks { course: String },
    OnlyAssignedVariations { course: String, written: usize, limit: usize },
    NoAssignedVariations { course: String, limit: usize },
    NoTeamAssignments { class_name: String },
    StaleAssignment { class_name: String, team: i64, leg: i64 },
}

impl MapSheetNotice {
    pub fn message(&self) -> String {
        match self {
            MapSheetNotice::InvalidForks { course } => format!("{course} の分岐と周回の設定に問題があるので、バリエーションの地図を出しません"),
            MapSheetNotice::OnlyAssignedVariations { course, written, limit } => {
                format!("{course} は分岐の組み合わせが {limit} 通りを超えるので、割り当てに使われている {written} 通りだけの地図を出します")
            }
            MapSheetNotice::NoAssignedVariations { course, limit } => {
                format!("{course} は分岐の組み合わせが {limit} 通りを超え、割り当てにも使われていないので、バリエーションの地図を出しません")
            }
            MapSheetNotice::NoTeamAssignments { class_name } => {
                format!("リレーのクラス {class_name} にチームごとの割り当てがないので、チーム×走順の地図を出しません")
            }
            MapSheetNotice::StaleAssignment { class_name, team, leg } => {
                format!("{class_name} のチーム {team} の {leg} 走の割り当てが今のコースの分岐と合わないので、その地図を出しません。割り当てを作り直してください")
            }
        }
    }
}

pub fn course_sheet(event: &Event, course: &Course) -> Result<MapSheet, SheetError> {
    let layout = if course.has_forking_elements() { event.overview_layout(course)? } else { event.layout(course)? };
    Ok(course_sheet_with(event, course, layout))
}

pub fn course_sheet_with(event: &Event, course: &Course, layout: CourseLayout<'static>) -> MapSheet {
    let names = class_names(event, &course.id);
    if !course.has_forking_elements() {
        return MapSheet { title: course.name.clone(), layout, label: label_text_for(&course.name, &names) };
    }
    let title = format!("{}（全体図）", course.name);
    let label = label_text_for(&title, &names).unwrap_or_else(|| title.clone());
    MapSheet { title, layout, label: Some(label) }
}

pub struct VariationSheets {
    pub sheets: Vec<MapSheet>,
    pub notices: Vec<MapSheetNotice>,
}

pub fn variation_sheets(event: &Event, course: &Course) -> Result<VariationSheets, SheetError> {
    if !course.has_forking_elements() {
        return Ok(VariationSheets { sheets: Vec::new(), notices: Vec::new() });
    }
    let output = if event.forking_problems().is_empty() { event.output_variations(course).ok() } else { None };
    let Some(output) = output else {
        return Ok(VariationSheets { sheets: Vec::new(), notices: vec![MapSheetNotice::InvalidForks { course: course.name.clone() }] });
    };
    let mut notices = Vec::new();
    if output.enumeration_was_truncated {
        let limit = ForkingLimits::VARIATIONS_PER_COURSE;
        notices.push(if output.variations.is_empty() {
            MapSheetNotice::NoAssignedVariations { course: course.name.clone(), limit }
        } else {
            MapSheetNotice::OnlyAssignedVariations { course: course.name.clone(), written: output.variations.len(), limit }
        });
    }
    let names = class_names(event, &course.id);
    let mut sheets = Vec::new();
    for variation in &output.variations {
        let Some(flat) = event.flattened(course, variation) else { continue };
        let label = label_text_for(&flat.name, &names).unwrap_or_else(|| flat.name.clone());
        sheets.push(MapSheet { title: flat.name.clone(), layout: event.layout(&flat)?, label: Some(label) });
    }
    Ok(VariationSheets { sheets, notices })
}

pub struct TeamLegPages {
    pub pages: Vec<TeamLegPage>,
    pub notices: Vec<MapSheetNotice>,
}

pub fn team_leg_pages(event: &Event, class_id: &CompetitionClassID) -> Result<TeamLegPages, SheetError> {
    let Some(relay) = event.competition_class(class_id) else {
        return Ok(TeamLegPages { pages: Vec::new(), notices: Vec::new() });
    };
    let mut saved = event.team_leg_assignments_of(class_id);
    if saved.is_empty() {
        return Ok(TeamLegPages { pages: Vec::new(), notices: vec![MapSheetNotice::NoTeamAssignments { class_name: relay.name.clone() }] });
    }
    saved.sort_by_key(|assignment| (assignment.leg, event.team(&assignment.team).map_or(0, |team| team.number)));
    let mut notices = Vec::new();
    let mut pages = Vec::new();
    for assignment in saved {
        let (Some(team), Some(course)) = (event.team(&assignment.team), event.course(&assignment.course)) else { continue };
        let Some(summary) = event.summary(course, &assignment.variation) else {
            notices.push(MapSheetNotice::StaleAssignment { class_name: relay.name.clone(), team: team.number, leg: assignment.leg });
            continue;
        };
        let label = team_leg_text(&relay.name, team.number, assignment.leg, &summary.name);
        let sheet = MapSheet { title: label.clone(), layout: event.layout(&summary.course)?, label: Some(label) };
        pages.push(TeamLegPage { sheet, team: team.clone(), leg: assignment.leg, summary });
    }
    Ok(TeamLegPages { pages, notices })
}

pub fn team_leg_index(pages: &[TeamLegPage]) -> String {
    let mut lines = vec!["page\tteam\tteam name\tleg\tvariation\tlength m\tcontrols".to_owned()];
    for (index, page) in pages.iter().enumerate() {
        let controls: Vec<String> = page
            .summary
            .control_codes
            .iter()
            .zip(&page.summary.numbers)
            .map(|(code, number)| number.as_ref().map_or_else(|| code.clone(), |number| format!("{number}:{code}")))
            .collect();
        lines.push(
            [
                (index + 1).to_string(),
                page.team.number.to_string(),
                page.team.name.clone(),
                page.leg.to_string(),
                page.summary.name.clone(),
                (page.summary.length.metres.round() as i64).to_string(),
                controls.join(" "),
            ]
            .join("\t"),
        );
    }
    lines.join("\n") + "\n"
}

pub fn file_name(name: &str) -> String {
    SheetName::file_name(name)
}

pub struct CourseUnit {
    pub course: Course,
    pub sheet: MapSheet,
    pub variations: Vec<MapSheet>,
    pub notices: Vec<MapSheetNotice>,
}

pub struct RelayUnit {
    pub relay: CompetitionClass,
    pub pages: Vec<TeamLegPage>,
    pub notices: Vec<MapSheetNotice>,
}

pub struct ExportUnits {
    pub courses: Vec<CourseUnit>,
    pub relays: Vec<RelayUnit>,
    pub includes_descriptions: bool,
}

impl ExportUnits {
    pub fn make(event: &Event, only: Option<&str>) -> Result<ExportUnits, SheetError> {
        let mut courses = Vec::new();
        for course in event.courses.iter().filter(|course| only.is_none_or(|name| course.name == name)) {
            let variations = variation_sheets(event, course)?;
            courses.push(CourseUnit { course: course.clone(), sheet: course_sheet(event, course)?, variations: variations.sheets, notices: variations.notices });
        }
        let mut relays = Vec::new();
        if only.is_none() {
            for relay in event.classes.iter().filter(|class| class.is_relay()) {
                let result = team_leg_pages(event, &relay.id)?;
                relays.push(RelayUnit { relay: relay.clone(), pages: result.pages, notices: result.notices });
            }
        }
        Ok(ExportUnits { courses, relays, includes_descriptions: only.is_none() })
    }
}

pub struct ExportPaths;

impl ExportPaths {
    pub fn course(course: &Course) -> String {
        format!("{}.pdf", file_name(&course.name))
    }

    pub fn variation(sheet: &MapSheet) -> String {
        format!("variations/{}.pdf", file_name(&sheet.title))
    }

    pub fn relay(relay: &CompetitionClass) -> String {
        format!("relay/{}.pdf", file_name(&relay.name))
    }

    pub fn relay_index(relay: &CompetitionClass) -> String {
        format!("relay/{}.tsv", file_name(&relay.name))
    }

    pub fn relay_page(relay: &CompetitionClass, page: &TeamLegPage, number: usize) -> String {
        format!("relay/{}/{number:03}_{}-{}.pdf", file_name(&relay.name), page.team.number, page.leg)
    }
}

pub struct AssignmentSheets {
    pub sheets: Vec<MapSheet>,
    pub notices: Vec<String>,
}

pub fn assignment_sheets(event: &Event, class_id: &CompetitionClassID) -> Result<AssignmentSheets, SheetError> {
    let Some(class) = event.competition_class(class_id) else { return Ok(AssignmentSheets { sheets: Vec::new(), notices: Vec::new() }) };
    if class.is_relay() {
        let result = team_leg_pages(event, class_id)?;
        return Ok(AssignmentSheets { sheets: result.pages.into_iter().map(|page| page.sheet).collect(), notices: result.notices.iter().map(MapSheetNotice::message).collect() });
    }
    let Some(course) = class.course_id.as_ref().and_then(|id| event.course(id)) else {
        return Ok(AssignmentSheets { sheets: Vec::new(), notices: vec![omstr_model::individual::IndividualProblem::NoCourse.message()] });
    };
    if !course.has_forking_elements() {
        return Ok(AssignmentSheets { sheets: vec![course_sheet(event, course)?], notices: Vec::new() });
    }
    let used: std::collections::HashSet<String> = event.variation_counts(class_id).iter().map(|(variation, _)| event.variation_name(course, variation)).collect();
    let result = variation_sheets(event, course)?;
    Ok(AssignmentSheets { sheets: result.sheets.into_iter().filter(|sheet| used.contains(&sheet.title)).collect(), notices: result.notices.iter().map(MapSheetNotice::message).collect() })
}
