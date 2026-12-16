use omstr_edit::document_state::pages::SidebarPage;
use omstr_edit::document_state::split_page::SplitPointRow;
use omstr_edit::split_editing::{SplitMoveDirection, SplitRefusal, SplitToggle};
use omstr_model::course_splits::{SplitNumbering, SplitStartMark};
use omstr_model::event::CourseControlID;
use wasm_bindgen::prelude::*;

use super::views::{
    RowActionView, SplitCardView, SplitChoiceView, SplitMoveView, SplitPointView, SplitPrintTargetView, SplitRangeMarkView, SplitRangeRowView, SplitRangesView, SplitsPageView,
};
use super::CanvasSession;

const RANGE_COLORS: [&str; 4] = ["#0E7490", "#BE185D", "#475569", "#4338CA"];
const UNPLACED_COLOR: &str = "#B45309";
const START_MARKS: [(SplitStartMark, &str); 2] = [(SplitStartMark::Start, "スタート（701）"), (SplitStartMark::MapExchange, "地図交換（715）")];
const NUMBERINGS: [SplitNumbering; 2] = [SplitNumbering::Continuing, SplitNumbering::Restarting];
const MOVES: [(SplitMoveDirection, &str); 2] = [(SplitMoveDirection::Backward, "back"), (SplitMoveDirection::Forward, "forward")];
const STOP_SPLIT: &str = "ここで分けるのをやめる";
const EMPTY_HELP: &str = "どのシートにも無い分割範囲の窓を、新しい 1 枚の紙に左から並べます";

pub fn range_mark(number: usize) -> SplitRangeMarkView {
    SplitRangeMarkView { number, color: RANGE_COLORS[(number.max(1) - 1) % RANGE_COLORS.len()] }
}

fn numbering_title(numbering: SplitNumbering, point: &SplitPointRow) -> String {
    match (numbering, point.continuing_from) {
        (SplitNumbering::Continuing, Some(from)) => format!("続けて振る（{from} から）"),
        (SplitNumbering::Continuing, None) => "続けて振る".to_string(),
        (SplitNumbering::Restarting, _) => "1 から振る".to_string(),
    }
}

impl CanvasSession {
    fn split_point_view(&self, point: &SplitPointRow) -> SplitPointView {
        let state = &self.state;
        let moves = MOVES
            .iter()
            .filter_map(|(direction, name)| {
                let target = state.split_move_title(point, *direction)?;
                let refusal = state.split_move_refusal_of(point, *direction);
                Some(SplitMoveView {
                    direction: name,
                    title: match direction {
                        SplitMoveDirection::Backward => format!("← {target} へ"),
                        SplitMoveDirection::Forward => format!("{target} へ →"),
                    },
                    enabled: refusal.is_none(),
                    help: refusal.map(|refusal| refusal.reason().to_string()).unwrap_or_else(|| format!("分け目の印・番号・窓はそのまま、{target} へ移します")),
                })
            })
            .collect();
        SplitPointView {
            range: point.range,
            title: format!("分け目 {}", point.title),
            marks: START_MARKS.iter().map(|(mark, title)| SplitChoiceView { title: (*title).to_string(), selected: point.split.start_mark == *mark }).collect(),
            end_note: state.split_end_note(point),
            numberings: NUMBERINGS.iter().map(|numbering| SplitChoiceView { title: numbering_title(*numbering, point), selected: point.split.numbering == *numbering }).collect(),
            numbering_note: state.split_numbering_note(point),
            moves,
            menu: vec![RowActionView { title: STOP_SPLIT, destructive: true, enabled: true }],
        }
    }

    pub(crate) fn splits_view(&self) -> Option<SplitsPageView> {
        if self.pages.page != SidebarPage::Splits {
            return None;
        }
        let state = &self.state;
        let course = state.course()?;
        if course.has_forking_elements() {
            return Some(SplitsPageView::Forked { reason: SplitRefusal::CourseHasForks.reason() });
        }
        if !course.has_splits() {
            return Some(SplitsPageView::Empty);
        }
        let ranges = state
            .split_range_rows()
            .into_iter()
            .map(|row| SplitRangeRowView {
                mark: range_mark(row.range.number),
                targets: state.print_targets(&row.range).into_iter().enumerate().map(|(index, target)| SplitPrintTargetView { index, title: target.title }).collect(),
                ends: row.ends,
                length: row.length,
            })
            .collect();
        let refusal = state.arrange_splits_refusal();
        Some(SplitsPageView::Ranges(SplitRangesView {
            summary: state.split_summary_line(),
            ranges,
            unplaced_color: UNPLACED_COLOR,
            arrange_title: state.arrange_splits_title(),
            arrange_enabled: refusal.is_none(),
            arrange_help: refusal.map_or(EMPTY_HELP, |refusal| refusal.reason()),
            to_stage_four: state.no_split_range_is_on_a_sheet(),
            points: state.split_points().iter().map(|point| self.split_point_view(point)).collect(),
        }))
    }

    pub(crate) fn split_card_view(&self, course_control: &CourseControlID) -> Option<SplitCardView> {
        let state = &self.state;
        let note = state.split_card_note(course_control);
        match state.split_toggle_of(course_control) {
            SplitToggle::Hidden => None,
            SplitToggle::On => {
                let range = state.range_starting(course_control).unwrap_or_else(|| state.next_range_number(course_control));
                Some(SplitCardView { checked: true, refusal: None, note: None, explanation: Some(state.split_card_explanation(range)), range: Some(range_mark(range)) })
            }
            SplitToggle::Off => Some(SplitCardView { checked: false, refusal: None, note, explanation: None, range: None }),
            SplitToggle::Refused(refusal) => Some(SplitCardView { checked: false, refusal: Some(refusal.reason()), note, explanation: None, range: None }),
        }
    }

    fn split_point(&self, range: usize) -> Result<SplitPointRow, JsError> {
        self.state.split_points().into_iter().find(|point| point.range == range).ok_or_else(|| JsError::new(&format!("分け目 {range} は無い")))
    }
}

#[wasm_bindgen]
impl CanvasSession {
    pub fn toggle_split_at(&mut self, course_control: &str) {
        self.state.toggle_split(&CourseControlID::new(course_control));
        self.after_change();
    }

    pub fn set_split_point_mark(&mut self, range: usize, index: usize) -> Result<(), JsError> {
        let point = self.split_point(range)?;
        let (mark, _) = START_MARKS.get(index).ok_or_else(|| JsError::new(&format!("印 {index} は無い")))?;
        self.state.set_split_start_mark_at(*mark, &point.course_control);
        self.after_change();
        Ok(())
    }

    pub fn set_split_point_numbering(&mut self, range: usize, index: usize) -> Result<(), JsError> {
        let point = self.split_point(range)?;
        let numbering = NUMBERINGS.get(index).ok_or_else(|| JsError::new(&format!("番号の振り方 {index} は無い")))?;
        self.state.set_split_numbering_at(*numbering, &point.course_control);
        self.after_change();
        Ok(())
    }

    pub fn move_split_point(&mut self, range: usize, direction: &str) -> Result<(), JsError> {
        let point = self.split_point(range)?;
        let (direction, _) = MOVES.iter().find(|(_, name)| *name == direction).ok_or_else(|| JsError::new(&format!("向き {direction} は無い")))?;
        self.state.move_split_point(&point.course_control, *direction);
        self.after_change();
        Ok(())
    }

    pub fn stop_split_point(&mut self, range: usize) -> Result<(), JsError> {
        let point = self.split_point(range)?;
        self.state.toggle_split(&point.course_control);
        self.after_change();
        Ok(())
    }

    pub fn open_split_print_target(&mut self, range: usize, index: usize) -> Result<(), JsError> {
        let row = self.state.split_range_rows().into_iter().find(|row| row.range.number == range).ok_or_else(|| JsError::new(&format!("分割範囲 {range} は無い")))?;
        let target = self.state.print_targets(&row.range).into_iter().nth(index).ok_or_else(|| JsError::new(&format!("印刷先 {index} は無い")))?;
        let request = self.state.open_print_target(&target);
        self.follow_request(request);
        self.after_change();
        Ok(())
    }

    pub fn arrange_unplaced_split_ranges(&mut self) {
        let context = sheet_context!(self);
        let request = self.state.arrange_unplaced_split_ranges(&context);
        self.follow_request(request);
        self.after_change();
    }

    pub fn show_sheets_of_stage_four(&mut self) {
        let request = self.state.show_sheets_of_stage_four();
        self.follow_request(request);
        self.after_change();
    }
}
