use std::collections::HashSet;

use omstr_model::event::{Course, CourseID, Event, UnderlayID};
use omstr_model::symbol_hiding::{UnderlaySymbolHiding, WhiteContent};
use omstr_model::symbol_hiding_rules::{MapSymbolEntry, SymbolCode, SymbolHidingInput, SymbolHidingPlan, SymbolHidingRules};

use crate::event_editing::{update_course, EditError};
use crate::press_rules::Stage;
use crate::swift_text::{canonical, canonical_order};
use crate::symbol_hiding_list::{canonical_set, HidingColumn, SymbolGroupKind, SymbolHidingGroup};

#[derive(Clone, Debug, PartialEq)]
pub enum SymbolHidingError {
    HiddenInOcad(String),
    NoWhite,
    Edit(EditError),
}

impl From<EditError> for SymbolHidingError {
    fn from(error: EditError) -> Self {
        SymbolHidingError::Edit(error)
    }
}

pub struct StagePlanInput<'a> {
    pub stage: Stage,
    pub draws_hidden_symbols: bool,
    pub course: &'a Course,
    pub underlay: &'a UnderlayID,
    pub symbols: &'a [MapSymbolEntry],
    pub north_line_codes: &'a HashSet<String>,
    pub is_overview: bool,
}

pub fn plan(input: StagePlanInput) -> SymbolHidingPlan {
    SymbolHidingRules::plan(SymbolHidingInput {
        course: input.course,
        underlay: input.underlay,
        symbols: input.symbols,
        north_line_codes: input.north_line_codes,
        draws_everything: input.stage == Stage::Map || input.draws_hidden_symbols,
        is_overview: input.is_overview,
    })
}

pub fn kept_north_line_codes(symbols: &[MapSymbolEntry], chosen: &HashSet<String>) -> HashSet<String> {
    if chosen.is_empty() {
        symbols.iter().filter(|symbol| symbol.code_number() == 601).map(|symbol| symbol.code.clone()).collect()
    } else {
        chosen.clone()
    }
}

pub fn update_symbol_hiding(
    event: &mut Event,
    course: &CourseID,
    underlay: &UnderlayID,
    body: impl FnOnce(&mut UnderlaySymbolHiding),
) -> Result<(), SymbolHidingError> {
    let order = event.underlay_order();
    update_course(event, course, |found| {
        let mut hiding = found.symbol_hiding_for(underlay);
        body(&mut hiding);
        found.set_symbol_hiding(hiding, &order);
        Ok(())
    })?;
    Ok(())
}

pub struct HidingTarget<'a> {
    pub course: &'a CourseID,
    pub underlay: &'a UnderlayID,
    pub symbols: &'a [MapSymbolEntry],
}

pub fn set_symbols_hidden(
    event: &mut Event,
    codes: &[String],
    hidden: bool,
    column: HidingColumn,
    target: &HidingTarget,
) -> Result<(), SymbolHidingError> {
    let ocad_hidden: HashSet<String> = target.symbols.iter().filter(|symbol| symbol.is_hidden_in_ocad).map(|symbol| canonical(&symbol.code)).collect();
    if hidden {
        if let Some(refused) = codes.iter().find(|code| ocad_hidden.contains(&canonical(code))) {
            return Err(SymbolHidingError::HiddenInOcad(refused.clone()));
        }
    }
    if column == HidingColumn::InWhite && hidden && event.course(target.course).is_none_or(|course| course.mask.is_none()) {
        return Err(SymbolHidingError::NoWhite);
    }
    let chosen = canonical_set(codes);
    update_symbol_hiding(event, target.course, target.underlay, |hiding| match (column, hidden) {
        (HidingColumn::Everywhere, true) => hiding.hidden_everywhere.extend(codes.iter().cloned()),
        (HidingColumn::Everywhere, false) => hiding.hidden_everywhere.retain(|code| !chosen.contains(&canonical(code))),
        (HidingColumn::InWhite, true) => {
            let everywhere = canonical_set(&hiding.hidden_everywhere);
            hiding.hidden_in_white.extend(codes.iter().filter(|code| !everywhere.contains(&canonical(code))).cloned());
        }
        (HidingColumn::InWhite, false) => hiding.hidden_in_white.retain(|code| !chosen.contains(&canonical(code))),
    })
}

pub fn toggle_group(event: &mut Event, group: &SymbolHidingGroup, column: HidingColumn, target: &HidingTarget) -> Result<(), SymbolHidingError> {
    let editable: Vec<String> =
        group.targets.iter().filter(|row| row.check(column).is_editable()).map(|row| row.symbol.code.clone()).collect();
    let hidden = group.check(column) != crate::symbol_hiding_list::GroupCheck::All;
    set_symbols_hidden(event, &editable, hidden, column, target)
}

pub fn keep_only_group(
    event: &mut Event,
    kind: SymbolGroupKind,
    column: HidingColumn,
    target: &HidingTarget,
    north_line_codes: &HashSet<String>,
) -> Result<(), SymbolHidingError> {
    let kept = canonical_set(&kept_north_line_codes(target.symbols, north_line_codes).into_iter().collect::<Vec<_>>());
    let selectable: Vec<&MapSymbolEntry> = target.symbols.iter().filter(|symbol| !symbol.is_hidden_in_ocad).collect();
    let others: Vec<String> = selectable
        .iter()
        .filter(|symbol| {
            let group = SymbolGroupKind::from_code_number(symbol.code_number());
            group != kind && group != SymbolGroupKind::OutsideCategories && !kept.contains(&canonical(&symbol.code))
        })
        .map(|symbol| symbol.code.clone())
        .collect();
    let own: Vec<String> =
        selectable.iter().filter(|symbol| SymbolGroupKind::from_code_number(symbol.code_number()) == kind).map(|symbol| symbol.code.clone()).collect();
    set_symbols_hidden(event, &own, false, column, target)?;
    set_symbols_hidden(event, &others, true, column, target)
}

pub fn copy_symbol_hiding(event: &mut Event, source: &CourseID, underlay: &UnderlayID, targets: &[CourseID]) -> Result<(), SymbolHidingError> {
    let original = event.course(source).ok_or(EditError::NoSuchCourse)?;
    let hiding = original.symbol_hiding_for(underlay);
    let draws_whole_map_in_circles = original.draws_whole_map_in_circles;
    for target in targets.iter().filter(|target| *target != source) {
        let has_white = event.course(target).is_some_and(|course| course.mask.is_some());
        update_symbol_hiding(event, target, underlay, |copied| {
            copied.hidden_everywhere = hiding.hidden_everywhere.clone();
            copied.hidden_in_white = if has_white { hiding.hidden_in_white.clone() } else { Vec::new() };
        })?;
        set_draws_whole_map_in_circles(event, draws_whole_map_in_circles, target)?;
    }
    Ok(())
}

pub fn set_draws_whole_map_in_circles(event: &mut Event, draws: bool, course: &CourseID) -> Result<(), SymbolHidingError> {
    Ok(update_course(event, course, |found| {
        found.draws_whole_map_in_circles = draws;
        Ok(())
    })?)
}

pub fn clear_symbol_hiding(event: &mut Event, course: &CourseID, underlay: &UnderlayID) -> Result<(), SymbolHidingError> {
    update_symbol_hiding(event, course, underlay, |hiding| *hiding = UnderlaySymbolHiding::new(underlay.clone()))
}

pub fn set_white_content(event: &mut Event, content: WhiteContent, course: &CourseID) -> Result<(), SymbolHidingError> {
    let mut refused = false;
    let result = update_course(event, course, |found| {
        let Some(mask) = &mut found.mask else {
            refused = true;
            return Err(EditError::NoSuchCourse);
        };
        mask.white_content = content;
        Ok(())
    });
    match (refused, result) {
        (true, _) => Err(SymbolHidingError::NoWhite),
        (false, Err(error)) => Err(SymbolHidingError::Edit(error)),
        (false, Ok(())) => Ok(()),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SymbolHidingNoticeKind {
    HidesNorthLineSymbols,
    HidesSafetySymbols(Vec<String>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SymbolHidingNotice {
    pub kind: SymbolHidingNoticeKind,
}

impl SymbolHidingNotice {
    pub fn message(&self) -> String {
        match &self.kind {
            SymbolHidingNoticeKind::HidesNorthLineSymbols => "磁北線の記号も隠しています".to_string(),
            SymbolHidingNoticeKind::HidesSafetySymbols(codes) => format!("⚠ 安全にかかわる記号を隠しています（{}）", codes.join("、")),
        }
    }

    pub fn notices(hiding: &UnderlaySymbolHiding, north_line_codes: &HashSet<String>) -> Vec<SymbolHidingNotice> {
        let mut seen = HashSet::new();
        let hidden: Vec<String> = hiding
            .hidden_everywhere
            .iter()
            .chain(hiding.hidden_in_white.iter())
            .filter(|code| seen.insert(canonical(code)))
            .cloned()
            .collect();
        let north = canonical_set(&north_line_codes.iter().cloned().collect::<Vec<_>>());
        let mut notices = Vec::new();
        if hidden.iter().any(|code| north.contains(&canonical(code))) {
            notices.push(SymbolHidingNotice { kind: SymbolHidingNoticeKind::HidesNorthLineSymbols });
        }
        let mut safety: Vec<String> = hidden.into_iter().filter(|code| SymbolCode::is_safety_related(code)).collect();
        safety.sort_by(|a, b| canonical_order(a, b));
        if !safety.is_empty() {
            notices.push(SymbolHidingNotice { kind: SymbolHidingNoticeKind::HidesSafetySymbols(safety) });
        }
        notices
    }
}
