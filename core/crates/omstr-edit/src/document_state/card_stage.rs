use omstr_model::event::ControlKind;

use super::pages::CardSubjectKind;
use super::DocumentState;
use crate::map_press::{CardSubject, MapCard};
use crate::picking::Selection;
use crate::press_rules::Stage;

impl Selection {
    pub fn owner_stage(&self) -> Stage {
        match self {
            Selection::Control(_) | Selection::PoolControl(_) | Selection::Number(_) | Selection::Leg { .. } | Selection::Bend { .. } | Selection::Handle { .. } => Stage::Course,
            Selection::Special(_) => Stage::WhiteAndSpecial,
        }
    }
}

impl CardSubject {
    pub fn page_kind(&self, owner: Stage) -> CardSubjectKind {
        match self {
            CardSubject::CustomObject(_) => CardSubjectKind::CustomObject,
            CardSubject::Selection(picked) if picked.owner_stage() == Stage::Course => CardSubjectKind::CourseObject,
            CardSubject::Selection(_) => CardSubjectKind::Special,
            CardSubject::Group(_) if owner == Stage::Course => CardSubjectKind::CourseObject,
            CardSubject::Group(_) => CardSubjectKind::Special,
        }
    }
}

impl DocumentState {
    pub fn circle_chosen_in_white_stage(&self, subject: &CardSubject) -> Option<Selection> {
        if self.stage != Stage::WhiteAndSpecial {
            return None;
        }
        let CardSubject::Selection(Selection::Control(id)) = subject else { return None };
        let control = self.view().control_id_of(id).and_then(|control| self.event.control(&control).cloned())?;
        (control.kind == ControlKind::Control).then(|| Selection::Control(id.clone()))
    }

    pub fn other_stage_card_lines(&self, owner: Stage, subject: &CardSubject) -> Vec<String> {
        if self.circle_chosen_in_white_stage(subject).is_none() {
            return vec![format!("段階 {} で直す物です", owner.numbered_title())];
        }
        vec![format!("動かす・外すのは段階 {}です", owner.numbered_title()), "ハサミ（G）で円の線をなぞると切れます".to_string()]
    }

    pub fn open_card_subject(&mut self, subject: CardSubject) {
        match subject {
            CardSubject::Selection(picked) => self.open_card_on(picked),
            CardSubject::CustomObject(id) => {
                self.selected_custom_object = Some(id);
                self.set_card(Some(MapCard::Selection));
            }
            CardSubject::Group(members) => self.show_group(members),
        }
    }
}
