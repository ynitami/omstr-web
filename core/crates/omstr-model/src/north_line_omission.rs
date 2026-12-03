use std::collections::{HashMap, HashSet};

use crate::event::{Course, CourseID, Event, Underlay, UnderlayID, UnderlayKind};
use crate::north_lines::{DrawnNorthLineExtent, NorthAngleReference, NorthLineSymbols};
use crate::symbology::CourseSymbolCatalog;

pub struct DrawnNorthLineRules;

impl DrawnNorthLineRules {
    pub fn appear(event: &Event, course: &Course, whitens: bool, underlays_have_north_lines: bool) -> bool {
        if course.omits_north_lines {
            return false;
        }
        let settings = &event.drawn_north_lines;
        let extent_allows = match settings.extent {
            DrawnNorthLineExtent::Off => false,
            DrawnNorthLineExtent::WhiteAreaWhenUnderlayHasNone => whitens && !underlays_have_north_lines,
            DrawnNorthLineExtent::WhiteArea => whitens,
            DrawnNorthLineExtent::WholeMap => true,
        };
        if !extent_allows {
            return false;
        }
        if !(settings.spacing.map_millimetres(event.map_scale, course.print_scale, CourseSymbolCatalog::isom2017_2()) > 0.0) {
            return false;
        }
        !(settings.angle_reference == NorthAngleReference::TrueNorth && event.georeferencer().is_err())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnderlayNorthLineSymbols {
    pub codes: HashMap<UnderlayID, HashSet<String>>,
    pub used_codes: HashMap<UnderlayID, HashSet<String>>,
}

impl UnderlayNorthLineSymbols {
    pub fn underlays_have_north_lines(&self) -> bool {
        self.codes.values().any(|codes| !codes.is_empty())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NorthLineOmissionReason {
    NotOcad,
    SetToNone,
    NotFoundAutomatically,
    NothingChosen,
    Unreadable,
}

impl NorthLineOmissionReason {
    pub fn undetermined_text(&self) -> &'static str {
        match self {
            NorthLineOmissionReason::NotOcad => "PDF・画像の下絵",
            NorthLineOmissionReason::SetToNone => "記号を「なし」にしています",
            NorthLineOmissionReason::NotFoundAutomatically => "自動では見つかりません",
            NorthLineOmissionReason::NothingChosen => "記号を選んでいません",
            NorthLineOmissionReason::Unreadable => "下絵を読めません",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemainingUnderlay {
    pub id: UnderlayID,
    pub name: String,
    pub reason: NorthLineOmissionReason,
}

pub struct NorthLineOmission;

impl NorthLineOmission {
    pub fn name(underlay: &Underlay) -> String {
        last_path_component(&underlay.relative_path)
    }

    pub fn reason(underlay: &Underlay, north_line_codes: Option<&HashSet<String>>) -> Option<NorthLineOmissionReason> {
        if underlay.kind != UnderlayKind::Ocad {
            return Some(NorthLineOmissionReason::NotOcad);
        }
        let Some(codes) = north_line_codes else { return Some(NorthLineOmissionReason::Unreadable) };
        if !codes.is_empty() {
            return None;
        }
        Some(match underlay.north_line_symbols {
            NorthLineSymbols::None => NorthLineOmissionReason::SetToNone,
            NorthLineSymbols::Automatic => NorthLineOmissionReason::NotFoundAutomatically,
            NorthLineSymbols::Chosen(_) => NorthLineOmissionReason::NothingChosen,
        })
    }

    pub fn remaining_underlays(underlays: &[Underlay], north_line_codes: &HashMap<UnderlayID, HashSet<String>>) -> Vec<RemainingUnderlay> {
        underlays
            .iter()
            .filter_map(|underlay| {
                NorthLineOmission::reason(underlay, north_line_codes.get(&underlay.id)).map(|reason| RemainingUnderlay {
                    id: underlay.id.clone(),
                    name: NorthLineOmission::name(underlay),
                    reason,
                })
            })
            .collect()
    }

    pub fn cannot_remove_text(remaining: &[RemainingUnderlay]) -> String {
        let names: Vec<&str> = remaining.iter().map(|underlay| underlay.name.as_str()).collect();
        format!("{}の磁北線は消せません（あれば残ります）", names.join("、"))
    }

    pub fn omitting_course_names(courses: &[Course]) -> Vec<String> {
        let mut seen: HashSet<&CourseID> = HashSet::new();
        courses.iter().filter(|course| course.omits_north_lines && seen.insert(&course.id)).map(|course| course.name.clone()).collect()
    }

    pub fn export_notice(names: &[String]) -> Option<String> {
        (!names.is_empty()).then(|| format!("磁北線を描かないコース（{}）を含めて書き出しました", names.join("、")))
    }
}

fn last_path_component(path: &str) -> String {
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return if path.starts_with('/') { "/".to_string() } else { String::new() };
    }
    trimmed.rsplit('/').next().unwrap_or(trimmed).to_string()
}
