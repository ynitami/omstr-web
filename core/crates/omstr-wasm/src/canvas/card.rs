use omstr_edit::document_state::pages::PageEntry;
use omstr_edit::later_stage::Outcome;
use omstr_edit::leg_trace::TraceTolerance;
use omstr_edit::leg_editing::{clear_gaps, set_length_measure, set_marked_route, straighten_leg};
use omstr_edit::map_press::{CardSubject, MapCard};
use omstr_edit::picking::Selection;
use omstr_edit::press_rules::{SectionCardAction, Stage};
use omstr_model::event::{CourseControlID, LengthMeasure, MarkedSpan};
use omstr_model::primitives::MapPoint;
use wasm_bindgen::prelude::*;

use super::editor::{stage_number, to_json};
use super::views::{CardKindView, CardPointsView, CardSubjectView, CardView, LegCardView, SectionCardView, TraceCardView, TraceToleranceView};
use super::CanvasSession;

fn card_kind(card: &MapCard) -> CardKindView {
    match card {
        MapCard::Selection => CardKindView::Selection,
        MapCard::Group => CardKindView::Group,
        MapCard::OtherStage(..) => CardKindView::OtherStage,
        MapCard::Section { .. } => CardKindView::Section,
        MapCard::Trace => CardKindView::Trace,
    }
}

fn subject_view(subject: &CardSubject) -> CardSubjectView {
    match subject {
        CardSubject::CustomObject(_) => CardSubjectView::Custom,
        CardSubject::Group(_) => CardSubjectView::Group,
        CardSubject::Selection(picked) => match picked {
            Selection::Control(_) | Selection::Number(_) => CardSubjectView::Control,
            Selection::PoolControl(_) => CardSubjectView::PoolControl,
            Selection::Leg { .. } | Selection::Bend { .. } | Selection::Handle { .. } => CardSubjectView::Leg,
            Selection::Special(_) => CardSubjectView::Special,
        },
    }
}

fn point_pair(point: MapPoint) -> [f64; 2] {
    [point.x, point.y]
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CardLeg {
    Subject,
    Previous,
}

impl CardLeg {
    fn named(name: &str) -> Result<CardLeg, JsError> {
        match name {
            "subject" => Ok(CardLeg::Subject),
            "previous" => Ok(CardLeg::Previous),
            _ => Err(JsError::new(&format!("カードのレッグ {name} は無い"))),
        }
    }
}

impl CanvasSession {
    fn card_leg(&self, which: CardLeg) -> Option<(CourseControlID, CourseControlID)> {
        let Some(CardSubject::Selection(picked)) = self.state.card_subject() else { return None };
        match (which, &picked) {
            (CardLeg::Subject, _) => picked.leg().map(|(from, to)| (from.clone(), to.clone())),
            (CardLeg::Previous, Selection::Control(id) | Selection::Number(id)) => self.state.previous_leg(id),
            (CardLeg::Previous, _) => None,
        }
    }

    fn leg_card_view(&self, leg: &(CourseControlID, CourseControlID), shows_shape: bool) -> Option<LegCardView> {
        let state = &self.state;
        let (a, b) = state.view().leg_controls(&leg.0, &leg.1)?;
        let data = state.course().and_then(|course| course.leg(&a, &b));
        Some(LegCardView {
            title: format!("{} → {}", state.label_of(&leg.0), state.label_of(&leg.1)),
            metres: state.leg_metres(&leg.1),
            along_path: data.is_some_and(|data| data.length_measure == LengthMeasure::AlongPath),
            marked: data.is_some_and(|data| data.marked_route.is_some()),
            has_gaps: data.is_some_and(|data| !data.gaps.is_empty()),
            shows_shape,
        })
    }

    pub(crate) fn card_view(&self) -> Option<CardView> {
        let state = &self.state;
        let card = state.card()?;
        let subject = state.card_subject()?;
        let (lines, owner_stage) = match card {
            MapCard::OtherStage(owner, subject) => (state.other_stage_card_lines(*owner, subject), Some(stage_number(*owner))),
            MapCard::Selection | MapCard::Group | MapCard::Section { .. } | MapCard::Trace => (Vec::new(), None),
        };
        let selection_card = *card == MapCard::Selection;
        let picked = match &subject {
            CardSubject::Selection(picked) if selection_card => Some(picked),
            CardSubject::Selection(_) | CardSubject::Group(_) | CardSubject::CustomObject(_) => None,
        };
        let leg = match picked {
            Some(Selection::Control(id) | Selection::Number(id)) => state.previous_leg(id).and_then(|leg| self.leg_card_view(&leg, false)),
            Some(picked @ (Selection::Leg { .. } | Selection::Bend { .. } | Selection::Handle { .. })) => {
                picked.leg().and_then(|(from, to)| self.leg_card_view(&(from.clone(), to.clone()), true))
            }
            Some(Selection::PoolControl(_) | Selection::Special(_)) | None => None,
        };
        Some(CardView {
            kind: card_kind(card),
            title: if *card == MapCard::Trace { state.trace_heading() } else { state.card_title(&subject) },
            subject: subject_view(&subject),
            lines,
            owner_stage,
            finish_refusal: match picked {
                Some(Selection::Control(_) | Selection::Number(_)) => state.finish_refusal_of_selection().map(|refusal| refusal.reason()),
                _ => None,
            },
            can_add_to_course: matches!(picked, Some(Selection::PoolControl(_))) && state.course().is_some(),
            delete_question: match picked {
                Some(Selection::PoolControl(id)) => Some(match state.courses_using_pool_control(id) {
                    0 => "このコントロールを消しますか".to_string(),
                    count => format!("ほかに {count} コースで使っています。消しますか"),
                }),
                _ => None,
            },
            leg,
            only_current_course: match picked {
                Some(Selection::Special(id)) => state.event().special_symbols.iter().find(|special| &special.id == id).map(|special| special.courses.is_some()),
                _ => None,
            },
            description: if selection_card { self.card_description_view() } else { None },
            trace: (*card == MapCard::Trace).then(|| self.trace_card_view()).flatten(),
            section: match card {
                MapCard::Section { from, to, button } => Some(SectionCardView {
                    bend_note: state.section_card_bend_note(from, to),
                    button: match button.action() {
                        SectionCardAction::Extend => "マスク区間をこのレッグまで伸ばす",
                        SectionCardAction::Add => "このレッグにマスク区間を足す",
                    },
                    enabled: button.refusal().is_none(),
                    refusal: state.section_card_refusal(from, to, *button),
                }),
                MapCard::Selection | MapCard::Group | MapCard::OtherStage(..) | MapCard::Trace => None,
            },
            split: match picked {
                Some(Selection::Control(id) | Selection::Number(id)) => self.split_card_view(id),
                _ => None,
            },
        })
    }

    fn trace_card_view(&self) -> Option<TraceCardView> {
        let state = &self.state;
        let traced = state.traced()?;
        let notices = state.trace_notices();
        Some(TraceCardView {
            tolerances: TraceTolerance::ALL_CASES
                .iter()
                .map(|tolerance| TraceToleranceView { name: tolerance.raw_value(), title: state.trace_tolerance_title(*tolerance), chosen: traced.tolerance == *tolerance })
                .collect(),
            summary: state.trace_summary(),
            notice: notices.as_ref().map(|notices| notices.line.clone()),
            notice_detail: notices.map(|notices| notices.detail),
        })
    }

    fn edit_card_leg(&mut self, which: &str, name: &str, change: impl FnOnce(&mut omstr_model::event::Event, &omstr_model::event::ControlID, &omstr_model::event::ControlID, &omstr_model::event::CourseID, &mut omstr_edit::document_state::RandomBytes) -> Result<(), omstr_edit::event_editing::EditError>) -> Result<(), JsError> {
        let leg = self.card_leg(CardLeg::named(which)?).ok_or_else(|| JsError::new("カードにレッグが無い"))?;
        self.state.edit_leg(&leg, name, change);
        self.after_change();
        Ok(())
    }
}

#[wasm_bindgen]
impl CanvasSession {
    pub fn card_points(&self) -> String {
        let state = &self.state;
        to_json(&CardPointsView {
            anchor: state.card_anchor().map(point_pair),
            keeps_visible: state.card_keeps_visible().into_iter().map(point_pair).collect(),
            keeps_visible_first: state.card_keeps_visible_first().into_iter().map(point_pair).collect(),
        })
    }

    pub fn close_card(&mut self) {
        self.state.close_card();
        self.after_change();
    }

    pub fn card_make_finish(&mut self) {
        self.state.make_selected_control_finish();
        self.after_change();
    }

    pub fn card_remove_from_course(&mut self) {
        self.state.remove_selection_from_course();
        self.after_change();
    }

    pub fn card_add_to_course(&mut self) {
        if let Some(Selection::PoolControl(id)) = self.state.selection().cloned() {
            self.state.add_pool_control_to_course(&id);
        }
        self.after_change();
    }

    pub fn card_delete_control(&mut self) {
        if let Some(Selection::PoolControl(id)) = self.state.selection().cloned() {
            self.state.delete_control_everywhere(&id);
        }
        self.after_change();
    }

    pub fn card_delete_group(&mut self) {
        self.state.delete_group();
        self.after_change();
    }

    pub fn card_delete(&mut self) {
        self.state.delete_selection();
        self.state.close_card();
        self.after_change();
    }

    pub fn card_toggle_split(&mut self) {
        if let Some(CardSubject::Selection(Selection::Control(id) | Selection::Number(id))) = self.state.card_subject() {
            self.state.toggle_split(&id);
        }
        self.after_change();
    }

    pub fn card_apply_section(&mut self) {
        if let Outcome::Opened(request) = self.state.apply_section_card() {
            self.follow_request(Some(request));
        }
        self.after_change();
    }

    pub fn card_go_to_stage(&mut self) {
        let (owner, subject) = match (self.state.card().cloned(), self.state.card_subject()) {
            (Some(MapCard::OtherStage(owner, subject)), _) => (owner, subject),
            (Some(MapCard::Section { .. }), Some(subject)) => (Stage::Course, subject),
            _ => return,
        };
        self.show_entry(PageEntry::Card(subject.page_kind(owner)));
        self.state.open_card_subject(subject);
        self.after_change();
    }

    pub fn set_card_leg_along_path(&mut self, which: &str, along: bool) -> Result<(), JsError> {
        let measure = if along { LengthMeasure::AlongPath } else { LengthMeasure::Straight };
        self.edit_card_leg(which, "測り方を変える", |event, a, b, course, random_bytes| set_length_measure(event, a, b, course, measure, random_bytes))
    }

    pub fn set_card_leg_marked(&mut self, which: &str, marked: bool) -> Result<(), JsError> {
        let span = marked.then(MarkedSpan::default);
        self.edit_card_leg(which, "マークトルート", |event, a, b, course, random_bytes| set_marked_route(event, a, b, course, span, random_bytes))
    }

    pub fn card_straighten_leg(&mut self) -> Result<(), JsError> {
        self.edit_card_leg("subject", "直線に戻す", straighten_leg)
    }

    pub fn card_clear_leg_gaps(&mut self) -> Result<(), JsError> {
        self.edit_card_leg("subject", "切れ目をすべて消す", clear_gaps)
    }

    pub fn choose_trace_tolerance(&mut self, name: &str) -> Result<(), JsError> {
        let tolerance = TraceTolerance::ALL_CASES.into_iter().find(|tolerance| tolerance.raw_value() == name).ok_or_else(|| JsError::new(&format!("沿い方 {name} は無い")))?;
        self.state.choose_trace_tolerance(tolerance);
        self.after_change();
        Ok(())
    }

    pub fn set_card_special_only_current(&mut self, only_current: bool) {
        if let Some(Selection::Special(id)) = self.state.selection().cloned() {
            self.state.set_special_symbol_courses(&id, only_current);
        }
        self.after_change();
    }
}
