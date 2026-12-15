use std::collections::HashSet;

use crate::event::{Course, UnderlayID};
use crate::north_lines::RGBColor;
use crate::symbol_hiding::WhiteContent;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MapSymbolShape {
    Area,
    Line,
    Point,
    Text,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MapSymbolEntry {
    pub number: i64,
    pub code: String,
    pub name: String,
    pub is_hidden_in_ocad: bool,
    pub is_used: bool,
    pub shape: MapSymbolShape,
    pub color: Option<RGBColor>,
}

impl MapSymbolEntry {
    pub fn new(number: i64, code: impl Into<String>, name: impl Into<String>, shape: MapSymbolShape) -> Self {
        MapSymbolEntry { number, code: code.into(), name: name.into(), is_hidden_in_ocad: false, is_used: true, shape, color: None }
    }

    pub fn code_number(&self) -> i64 {
        SymbolCode::number(&self.code)
    }
}

pub struct SymbolCode;

impl SymbolCode {
    pub const SAFETY_RELATED_NUMBERS: [i64; 2] = [520, 709];

    pub fn number(code: &str) -> i64 {
        code.split('.').find(|piece| !piece.is_empty()).and_then(|piece| piece.parse().ok()).unwrap_or(-1)
    }

    pub fn safety_related_numbers() -> HashSet<i64> {
        SymbolCode::SAFETY_RELATED_NUMBERS.into_iter().collect()
    }

    pub fn is_safety_related(code: &str) -> bool {
        SymbolCode::SAFETY_RELATED_NUMBERS.contains(&SymbolCode::number(code))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolHidingPlan {
    pub outside_white: HashSet<String>,
    pub inside_white: HashSet<String>,
    pub white_content: WhiteContent,
    pub redrawn_north_lines: HashSet<String>,
    pub underlay_has_north_lines: bool,
    pub hidden_only_as_omitted_north_lines: HashSet<String>,
    pub inside_circles: Option<HashSet<String>>,
}

impl SymbolHidingPlan {
    pub fn nothing_hidden(north_line_codes: &HashSet<String>) -> SymbolHidingPlan {
        SymbolHidingPlan {
            outside_white: HashSet::new(),
            inside_white: HashSet::new(),
            white_content: WhiteContent::White,
            redrawn_north_lines: north_line_codes.clone(),
            underlay_has_north_lines: !north_line_codes.is_empty(),
            hidden_only_as_omitted_north_lines: HashSet::new(),
            inside_circles: None,
        }
    }

    pub fn draws_reduced_map_in_white(&self) -> bool {
        self.white_content == WhiteContent::MapWithoutHiddenSymbols
    }

    fn counted(&self) -> HashSet<String> {
        if self.draws_reduced_map_in_white() {
            self.outside_white.union(&self.inside_white).cloned().collect()
        } else {
            self.outside_white.clone()
        }
    }

    pub fn shown_hidden_count(&self, symbols: &[MapSymbolEntry]) -> usize {
        let hidden: HashSet<String> = self.counted().difference(&self.hidden_only_as_omitted_north_lines).cloned().collect();
        symbols.iter().filter(|symbol| symbol.is_used && !symbol.is_hidden_in_ocad && hidden.contains(&symbol.code)).count()
    }

    fn omitting_north_lines(&self, codes: &HashSet<String>) -> SymbolHidingPlan {
        let counted = self.counted();
        SymbolHidingPlan {
            outside_white: self.outside_white.union(codes).cloned().collect(),
            inside_white: self.inside_white.union(codes).cloned().collect(),
            white_content: self.white_content,
            redrawn_north_lines: HashSet::new(),
            underlay_has_north_lines: self.underlay_has_north_lines,
            hidden_only_as_omitted_north_lines: codes.difference(&counted).cloned().collect(),
            inside_circles: self.inside_circles.clone(),
        }
    }

    fn drawing_whole_map_in_circles(self, shown: HashSet<String>) -> SymbolHidingPlan {
        if shown.is_empty() {
            return self;
        }
        let inside_circles = Some(self.outside_white.difference(&shown).cloned().collect());
        SymbolHidingPlan { inside_circles, ..self }
    }
}

pub struct SymbolHidingRules;

pub struct SymbolHidingInput<'a> {
    pub course: &'a Course,
    pub underlay: &'a UnderlayID,
    pub symbols: &'a [MapSymbolEntry],
    pub north_line_codes: &'a HashSet<String>,
    pub draws_everything: bool,
    pub is_overview: bool,
}

impl SymbolHidingRules {
    pub fn plan(input: SymbolHidingInput) -> SymbolHidingPlan {
        if input.draws_everything {
            return SymbolHidingPlan::nothing_hidden(input.north_line_codes);
        }
        let selectable: HashSet<&String> = input.symbols.iter().filter(|symbol| !symbol.is_hidden_in_ocad).map(|symbol| &symbol.code).collect();
        let stored = input.course.symbol_hiding_for(input.underlay);
        let everywhere: HashSet<String> = stored.hidden_everywhere.iter().filter(|code| selectable.contains(code)).cloned().collect();
        let content = if input.is_overview || input.course.mask.is_none() { WhiteContent::White } else { input.course.white_content() };
        let inside = if content == WhiteContent::MapWithoutHiddenSymbols {
            everywhere.iter().cloned().chain(stored.hidden_in_white.iter().filter(|code| selectable.contains(code)).cloned()).collect()
        } else {
            everywhere.clone()
        };
        let redrawn = if content == WhiteContent::White {
            input.north_line_codes.difference(&everywhere).cloned().collect()
        } else {
            HashSet::new()
        };
        let everywhere_chosen = everywhere.clone();
        let chosen = SymbolHidingPlan {
            outside_white: everywhere,
            inside_white: inside,
            white_content: content,
            redrawn_north_lines: redrawn,
            underlay_has_north_lines: !input.north_line_codes.is_empty(),
            hidden_only_as_omitted_north_lines: HashSet::new(),
            inside_circles: None,
        };
        let planned = if input.course.omits_north_lines { chosen.omitting_north_lines(input.north_line_codes) } else { chosen };
        if !input.course.draws_whole_map_in_circles {
            return planned;
        }
        let omitted = if input.course.omits_north_lines { input.north_line_codes.clone() } else { HashSet::new() };
        planned.drawing_whole_map_in_circles(everywhere_chosen.difference(&omitted).cloned().collect())
    }
}

pub struct WholeMapInCirclesText;

impl WholeMapInCirclesText {
    pub const OCAD_NOTICE: &'static str = "円の内側で切った線は破線の模様が元の地図とずれることがあります。点記号と文字は基準点が円の内側なら丸ごと残すので、円からはみ出すことがあります";

    pub fn explanation(course: &Course) -> String {
        if !course.draws_whole_map_in_circles {
            return "コントロール円・スタートの三角・フィニッシュの円・地図の交換の円の内側でも、隠した記号は描きません".to_string();
        }
        format!(
            "コントロール円・スタートの三角・フィニッシュの円・地図の交換の円の内側は、隠した記号も描きます。白の中は白のままです。OCAD の書き出しでは、{}",
            WholeMapInCirclesText::OCAD_NOTICE
        )
    }

    pub fn export_notice(course_name: &str) -> String {
        format!("{course_name}: 円の中に隠す前の地図を描きました。{}", WholeMapInCirclesText::OCAD_NOTICE)
    }
}
