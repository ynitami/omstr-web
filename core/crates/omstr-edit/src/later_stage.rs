use omstr_model::event::{Correspondence, CourseControlID, UnderlayID};
use omstr_model::primitives::MapPoint;

use crate::map_menu::MapMenuCommand;
use crate::press_rules::{PressAction, SectionCardButton};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LaterStage {
    W3b,
    W3c,
    W3d,
    W4a,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LaterWork {
    RegistrationClick,
    PlaceCustomObject,
    RemoveCustomObject,
    MoveCustomObject,
    MoveCustomObjectVertex,
    StartTrace,
    ContinueTrace,
    ClearDescriptionField,
    AddBranch,
    AddDrawnMaskEdit,
    ApplySectionCard,
    SelectWindowOnMap,
    StartMapWindowDrag,
    StartPrintAreaEdit,
    StartDescriptionMove,
    ToggleSplit,
}

impl LaterWork {
    pub fn stage(self) -> LaterStage {
        match self {
            LaterWork::RegistrationClick => LaterStage::W4a,
            LaterWork::PlaceCustomObject
            | LaterWork::RemoveCustomObject
            | LaterWork::MoveCustomObject
            | LaterWork::MoveCustomObjectVertex
            | LaterWork::StartTrace
            | LaterWork::ContinueTrace
            | LaterWork::ClearDescriptionField => LaterStage::W3b,
            LaterWork::AddBranch => LaterStage::W3c,
            LaterWork::AddDrawnMaskEdit
            | LaterWork::ApplySectionCard
            | LaterWork::SelectWindowOnMap
            | LaterWork::StartMapWindowDrag
            | LaterWork::StartPrintAreaEdit
            | LaterWork::StartDescriptionMove
            | LaterWork::ToggleSplit => LaterStage::W3d,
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
    Later(LaterCall),
}

impl Outcome {
    pub fn later(&self) -> Option<&LaterCall> {
        match self {
            Outcome::Later(call) => Some(call),
            Outcome::Done => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TraceDraft {
    pub points: Vec<MapPoint>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TracedLeg {
    pub from: CourseControlID,
    pub to: CourseControlID,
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
