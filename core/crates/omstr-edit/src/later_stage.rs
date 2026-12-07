use omstr_model::event::{Correspondence, UnderlayID};
use omstr_model::primitives::MapPoint;

use crate::document_state::pages::PageRequest;
use crate::map_menu::MapMenuCommand;
use crate::press_rules::{PressAction, SectionCardButton};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LaterStage {
    W4a,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LaterWork {
    RegistrationClick,
}

impl LaterWork {
    pub fn stage(self) -> LaterStage {
        match self {
            LaterWork::RegistrationClick => LaterStage::W4a,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum LaterTrigger {
    Click(PressAction),
    Drag(PressAction),
    Release,
    Menu(MapMenuCommand),
    DeleteKey,
    ReturnKey,
    SectionCard(SectionCardButton),
}

#[derive(Clone, Debug, PartialEq)]
pub struct LaterCall {
    pub trigger: LaterTrigger,
    pub work: LaterWork,
}

impl LaterCall {
    pub fn new(trigger: LaterTrigger, work: LaterWork) -> LaterCall {
        LaterCall { trigger, work }
    }

    pub fn stage(&self) -> LaterStage {
        self.work.stage()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Done,
    Opened(PageRequest),
    Later(LaterCall),
}

impl Outcome {
    pub fn later(&self) -> Option<&LaterCall> {
        match self {
            Outcome::Later(call) => Some(call),
            Outcome::Done | Outcome::Opened(_) => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RegistrationSession {
    pub underlay: UnderlayID,
    pub pairs: Vec<Correspondence>,
    pub pending_underlay_point: Option<MapPoint>,
}

impl RegistrationSession {
    pub fn new(underlay: UnderlayID) -> RegistrationSession {
        RegistrationSession { underlay, pairs: Vec::new(), pending_underlay_point: None }
    }
}
