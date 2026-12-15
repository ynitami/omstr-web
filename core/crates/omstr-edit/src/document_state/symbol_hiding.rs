use std::collections::HashSet;

use omstr_model::event::{Course, CourseID, Underlay, UnderlayID, UnderlayKind};
use omstr_model::north_lines::NorthLineSymbols;
use omstr_model::symbol_hiding::WhiteContent;
use omstr_model::symbol_hiding_rules::MapSymbolEntry;

use super::DocumentState;
use crate::press_rules::Stage;
use crate::symbol_hiding_editing::{
    self, plan, HidingTarget, StagePlanInput, SymbolHidingError, SymbolHidingNotice,
};
use crate::symbol_hiding_list::{GroupCheck, HidingColumn, SymbolGroupKind, SymbolHidingGroup, SymbolHidingList};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HiddenSymbolsBadge {
    Hiding(usize),
    DrawingEverything,
    Redrawing,
    OmittingNorthLines { hidden: usize, remaining_underlays: bool },
    DrawingNorthLinesOnScreen { hides_symbols: bool },
}

impl HiddenSymbolsBadge {
    pub fn text(self) -> String {
        match self {
            HiddenSymbolsBadge::Hiding(count) => format!("記号を {count} 個隠しています"),
            HiddenSymbolsBadge::DrawingEverything => "隠した記号も描いています".to_string(),
            HiddenSymbolsBadge::Redrawing => "描き直しています…".to_string(),
            HiddenSymbolsBadge::OmittingNorthLines { hidden, remaining_underlays } => {
                let head = if hidden > 0 { format!("記号を {hidden} 個隠しています・磁北線なし") } else { "磁北線を描いていません".to_string() };
                if remaining_underlays {
                    format!("{head}・消せない下絵あり")
                } else {
                    head
                }
            }
            HiddenSymbolsBadge::DrawingNorthLinesOnScreen { hides_symbols } => {
                if hides_symbols { "画面だけ隠した記号と磁北線も出しています" } else { "画面だけ磁北線も出しています" }.to_string()
            }
        }
    }

    pub fn help(self) -> String {
        match self {
            HiddenSymbolsBadge::Hiding(_) | HiddenSymbolsBadge::DrawingEverything | HiddenSymbolsBadge::Redrawing => {
                "地図で使っている記号だけを数えます。押すと「隠した記号も描く」を切り替えます".to_string()
            }
            HiddenSymbolsBadge::OmittingNorthLines { hidden, .. } => format!(
                "押すと、画面だけで{}を見ます。書き出しは変わりません。磁北線を描くかは「磁北線」のページで決めます",
                if hidden > 0 { "隠した記号と磁北線" } else { "磁北線" }
            ),
            HiddenSymbolsBadge::DrawingNorthLinesOnScreen { .. } => "押すと、画面も書き出しと同じ見え方に戻します".to_string(),
        }
    }
}

pub struct UnderlaySymbols<'a> {
    pub underlay: &'a UnderlayID,
    pub symbols: &'a [MapSymbolEntry],
    pub north_line_codes: &'a HashSet<String>,
}

pub fn describe_symbol_hiding_error(error: &SymbolHidingError) -> String {
    match error {
        SymbolHidingError::HiddenInOcad(code) => format!("hiddenInOcad({code:?})"),
        SymbolHidingError::NoWhite => "noWhite".to_string(),
        SymbolHidingError::Edit(error) => error.description(),
    }
}

fn white_content(course: &Course) -> WhiteContent {
    course.mask.as_ref().map(|mask| mask.white_content).unwrap_or(WhiteContent::White)
}

impl DocumentState {
    pub fn draws_hidden_symbols(&self) -> bool {
        self.draws_hidden_symbols
    }

    pub fn toggle_draws_hidden_symbols(&mut self) {
        self.draws_hidden_symbols = !self.draws_hidden_symbols;
    }

    pub fn canvas_hiding_course(&self) -> Option<Course> {
        self.view().shown_course.or_else(|| self.course().cloned())
    }

    pub fn set_symbols_hidden(&mut self, codes: &[String], hidden: bool, column: HidingColumn, symbols: &UnderlaySymbols) {
        let Some(course) = self.course_id.clone() else { return };
        let name = if hidden { "地図の記号を隠す" } else { "隠すのをやめる" };
        let target = HidingTarget { course: &course, underlay: symbols.underlay, symbols: symbols.symbols };
        self.perform_any(name, describe_symbol_hiding_error, |event, _| symbol_hiding_editing::set_symbols_hidden(event, codes, hidden, column, &target));
    }

    pub fn toggle_symbol_group(&mut self, group: &SymbolHidingGroup, column: HidingColumn, symbols: &UnderlaySymbols) {
        let Some(course) = self.course_id.clone() else { return };
        let name = if group.check(column) != GroupCheck::All { "地図の記号を隠す" } else { "隠すのをやめる" };
        let target = HidingTarget { course: &course, underlay: symbols.underlay, symbols: symbols.symbols };
        self.perform_any(name, describe_symbol_hiding_error, |event, _| symbol_hiding_editing::toggle_group(event, group, column, &target));
    }

    pub fn keep_only_symbol_group(&mut self, kind: SymbolGroupKind, column: HidingColumn, symbols: &UnderlaySymbols) {
        let Some(course) = self.course_id.clone() else { return };
        let target = HidingTarget { course: &course, underlay: symbols.underlay, symbols: symbols.symbols };
        self.perform_any("このまとめだけ残す", describe_symbol_hiding_error, |event, _| {
            symbol_hiding_editing::keep_only_group(event, kind, column, &target, symbols.north_line_codes)
        });
    }

    pub fn copy_symbol_hiding(&mut self, underlay: &UnderlayID, targets: &[CourseID]) {
        let Some(course) = self.course_id.clone() else { return };
        self.perform_any("ほかのコースへ写す", describe_symbol_hiding_error, |event, _| symbol_hiding_editing::copy_symbol_hiding(event, &course, underlay, targets));
    }

    pub fn clear_symbol_hiding(&mut self, underlay: &UnderlayID) {
        let Some(course) = self.course_id.clone() else { return };
        self.perform_any("隠すのをすべてやめる", describe_symbol_hiding_error, |event, _| symbol_hiding_editing::clear_symbol_hiding(event, &course, underlay));
    }

    pub fn set_draws_whole_map_in_circles(&mut self, draws: bool) {
        let Some(course) = self.course_id.clone() else { return };
        let name = if draws { "円の中は隠す前の地図を描く" } else { "円の中も隠す" };
        self.perform_any(name, describe_symbol_hiding_error, |event, _| symbol_hiding_editing::set_draws_whole_map_in_circles(event, draws, &course));
    }

    pub fn set_white_content(&mut self, content: WhiteContent) {
        let Some(course) = self.course_id.clone() else { return };
        self.perform_any("白の部分を変える", describe_symbol_hiding_error, |event, _| symbol_hiding_editing::set_white_content(event, content, &course));
    }

    pub fn hiding_underlay_choices(&self) -> Vec<&Underlay> {
        self.event.underlays.iter().filter(|underlay| underlay.kind == UnderlayKind::Ocad).collect()
    }

    pub fn hiding_underlay(&self, chosen: Option<&UnderlayID>) -> Option<UnderlayID> {
        let choices: Vec<&UnderlayID> = self.hiding_underlay_choices().into_iter().map(|underlay| &underlay.id).collect();
        if let Some(chosen) = chosen.filter(|chosen| choices.contains(chosen)) {
            return Some(chosen.clone());
        }
        if let Some(reference) = self.event.reference_underlay_id.as_ref().filter(|reference| choices.contains(reference)) {
            return Some(reference.clone());
        }
        choices.first().map(|id| (*id).clone())
    }

    pub fn hiding_underlay_is_reference(&self, chosen: Option<&UnderlayID>) -> bool {
        self.hiding_underlay(chosen) == self.event.reference_underlay_id
    }

    pub fn symbol_hiding_list(&self, symbols: &UnderlaySymbols, search: &str, shows_unused: bool) -> Option<SymbolHidingList> {
        let course = self.course()?;
        if symbols.symbols.is_empty() {
            return None;
        }
        Some(SymbolHidingList::new(symbols.symbols, &course.symbol_hiding_for(symbols.underlay), search, shows_unused))
    }

    pub fn symbol_hiding_notices(&self, symbols: &UnderlaySymbols) -> Vec<SymbolHidingNotice> {
        let Some(course) = self.course() else { return Vec::new() };
        SymbolHidingNotice::notices(&course.symbol_hiding_for(symbols.underlay), symbols.north_line_codes)
    }

    pub fn shows_drawing_hidden_notice(&self) -> bool {
        let Some(course) = self.course().filter(|_| self.draws_hidden_symbols) else { return false };
        !course.hides_nothing() || course.omits_north_lines
    }

    pub fn drawing_hidden_notice(&self) -> &'static str {
        let reduced = self.course().is_some_and(|course| white_content(course) == WhiteContent::MapWithoutHiddenSymbols && course.mask.is_some());
        let Some(course) = self.course().filter(|course| course.omits_north_lines) else {
            return if reduced {
                "隠した記号も描いているので、隠した記号と記号を減らした地図は画面に出ていません"
            } else {
                "隠した記号も描いているので、隠した記号は画面に出ていません"
            };
        };
        if course.hides_nothing() {
            return "隠した記号も描いているので、磁北線も画面に出ています（書き出しには出ません）";
        }
        if reduced {
            "隠した記号も描いているので、記号を減らした地図は画面に出ていません。隠した記号と磁北線も画面に出ています（書き出しには出ません）"
        } else {
            "隠した記号も描いているので、隠した記号と磁北線も画面に出ています（書き出しには出ません）"
        }
    }

    pub fn white_list_has_no_effect_yet(&self, symbols_of: impl Fn(&UnderlayID) -> Vec<MapSymbolEntry>) -> bool {
        let Some(course) = self.course() else { return false };
        if course.mask.is_none() || white_content(course) != WhiteContent::MapWithoutHiddenSymbols {
            return false;
        }
        !course.symbol_hiding.iter().any(|hiding| {
            let used: HashSet<String> = symbols_of(&hiding.underlay).into_iter().filter(|symbol| symbol.is_used).map(|symbol| symbol.code).collect();
            hiding.hidden_in_white.iter().any(|code| used.contains(code))
        })
    }

    pub fn north_line_summary(&self) -> String {
        let reference = self.event.underlays.iter().find(|underlay| Some(&underlay.id) == self.event.reference_underlay_id.as_ref() && underlay.kind == UnderlayKind::Ocad);
        let underlay = reference.or_else(|| self.hiding_underlay_choices().into_iter().next());
        let mode = match underlay.map(|underlay| &underlay.north_line_symbols) {
            Some(NorthLineSymbols::Chosen(_)) => "選ぶ",
            Some(NorthLineSymbols::None) => "なし",
            Some(NorthLineSymbols::Automatic) | None => "自動",
        };
        match self.course() {
            None => format!("全コース共通・{mode}"),
            Some(course) => format!("{}・記号は{mode}", if course.omits_north_lines { "描かない" } else { "描く" }),
        }
    }

    pub fn hidden_symbols_badge(&self, underlays: &[UnderlaySymbols], is_building: bool, remaining_north_line_underlays: bool) -> Option<HiddenSymbolsBadge> {
        if self.stage == Stage::Map || self.is_paper() {
            return None;
        }
        let course = self.canvas_hiding_course()?;
        if course.symbol_hiding.is_empty() && !course.omits_north_lines {
            return None;
        }
        if self.draws_hidden_symbols {
            return Some(if course.omits_north_lines {
                HiddenSymbolsBadge::DrawingNorthLinesOnScreen { hides_symbols: course.symbol_hiding.iter().any(|hiding| !hiding.is_empty()) }
            } else {
                HiddenSymbolsBadge::DrawingEverything
            });
        }
        if is_building {
            return Some(HiddenSymbolsBadge::Redrawing);
        }
        let is_overview = self.mask_editable_course_id().is_none();
        let count: usize = underlays
            .iter()
            .map(|entry| {
                plan(StagePlanInput {
                    stage: self.stage,
                    draws_hidden_symbols: self.draws_hidden_symbols,
                    course: &course,
                    underlay: entry.underlay,
                    symbols: entry.symbols,
                    north_line_codes: entry.north_line_codes,
                    is_overview,
                })
                .shown_hidden_count(entry.symbols)
            })
            .sum();
        if course.omits_north_lines {
            return Some(HiddenSymbolsBadge::OmittingNorthLines { hidden: count, remaining_underlays: remaining_north_line_underlays });
        }
        (count > 0).then_some(HiddenSymbolsBadge::Hiding(count))
    }
}
