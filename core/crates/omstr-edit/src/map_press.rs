use omstr_model::custom_objects::CustomObjectID;
use omstr_model::event::{ControlID, CourseControlID, Event};
use omstr_model::forking::BranchID;
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::sheet::{SheetID, SheetWindowID};

use crate::later_stage::LaterCall;
use crate::leg_plus::LegPlus;
use crate::picking::Selection;
pub use crate::print_area_handles::PrintAreaHit;
use crate::press_rules::{PressAction, PressModifiers, PressTarget, SectionCardButton, Stage};
use crate::selection_group::{DuplicateDraft, SelectionGroup};
use crate::tool::MaskShapeKind;

pub const PICK_TOLERANCE_POINTS: f64 = 4.0;
pub const DRAG_THRESHOLD_POINTS: f64 = 4.0;
pub const PAPER_GAP_MILLIMETRES: f64 = 1.0;

pub fn map_per_point(tolerance: f64) -> f64 {
    tolerance / PICK_TOLERANCE_POINTS
}

#[derive(Clone, Debug, PartialEq)]
pub enum CardSubject {
    Selection(Selection),
    CustomObject(CustomObjectID),
    Group(SelectionGroup),
}

#[derive(Clone, Debug, PartialEq)]
pub enum MapCard {
    Selection,
    Group,
    OtherStage(Stage, CardSubject),
    Section { from: CourseControlID, to: CourseControlID, button: SectionCardButton },
    Trace,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MapWindowHit {
    pub sheet: SheetID,
    pub window: SheetWindowID,
    pub horizontal_edge: Option<bool>,
}

impl MapWindowHit {
    pub fn new(sheet: SheetID, window: SheetWindowID) -> MapWindowHit {
        MapWindowHit { sheet, window, horizontal_edge: None }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LaterStageHits {
    pub window_handle: Option<(MapWindowHit, PressTarget)>,
    pub window_tag: Option<MapWindowHit>,
    pub window_line: Option<MapWindowHit>,
    pub split_tag: Option<CourseControlID>,
    pub print_area: Option<PrintAreaHit>,
    pub editable_print_area: Option<MapRect>,
    pub description_table: bool,
    pub custom_object: Option<CustomObjectID>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PressInput {
    pub point: MapPoint,
    pub tolerance: f64,
    pub click_count: u32,
    pub modifiers: PressModifiers,
    pub breaking_smooth: bool,
    pub hits: LaterStageHits,
}

impl PressInput {
    pub fn new(point: MapPoint, tolerance: f64) -> PressInput {
        PressInput { point, tolerance, click_count: 1, modifiers: PressModifiers::NONE, breaking_smooth: false, hits: LaterStageHits::default() }
    }

    pub fn clicks(mut self, click_count: u32) -> PressInput {
        self.click_count = click_count;
        self
    }

    pub fn modifiers(mut self, modifiers: PressModifiers) -> PressInput {
        self.modifiers = modifiers;
        self
    }

    pub fn breaking_smooth(mut self, breaking_smooth: bool) -> PressInput {
        self.breaking_smooth = breaking_smooth;
        self
    }

    pub fn hits(mut self, hits: LaterStageHits) -> PressInput {
        self.hits = hits;
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PendingPress {
    pub point: MapPoint,
    pub tolerance: f64,
    pub picked: Option<Selection>,
    pub custom_object: Option<CustomObjectID>,
    pub custom_vertex: Option<usize>,
    pub other_branch: Option<BranchID>,
    pub print_area_hit: Option<PrintAreaHit>,
    pub editable_print_area: Option<MapRect>,
    pub target: PressTarget,
    pub click_count: u32,
    pub modifiers: PressModifiers,
    pub breaking_smooth: bool,
    pub window: Option<MapWindowHit>,
    pub plus: Option<LegPlus>,
}

impl PendingPress {
    pub fn new(input: &PressInput, target: PressTarget) -> PendingPress {
        PendingPress {
            point: input.point,
            tolerance: input.tolerance,
            picked: None,
            custom_object: None,
            custom_vertex: None,
            other_branch: None,
            print_area_hit: None,
            editable_print_area: None,
            target,
            click_count: input.click_count,
            modifiers: input.modifiers,
            breaking_smooth: input.breaking_smooth,
            window: None,
            plus: None,
        }
    }
}

pub fn reaches(action: &PressAction) -> bool {
    match action {
        PressAction::AddToCourse
        | PressAction::SelectAndOpenCard
        | PressAction::Select
        | PressAction::EditLeg
        | PressAction::OtherStageCard(_)
        | PressAction::SectionCard(_)
        | PressAction::ShowBranch
        | PressAction::ToggleInSelection => true,
        PressAction::Place
        | PressAction::AddVertex
        | PressAction::FinishDrawing
        | PressAction::CloseDrawing
        | PressAction::Draw
        | PressAction::Move
        | PressAction::Reshape
        | PressAction::AddBend
        | PressAction::InsertBend
        | PressAction::Trace
        | PressAction::ContinueTrace
        | PressAction::Pan
        | PressAction::Marquee
        | PressAction::Duplicate
        | PressAction::CloseCard
        | PressAction::Deselect
        | PressAction::SelectWindow
        | PressAction::Nothing(_) => false,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Gesture {
    Pan,
    Move { selection: Selection, start: MapPoint, base: Event },
    MoveGroup { group: SelectionGroup, start: MapPoint, base: Event },
    Duplicate { draft: DuplicateDraft, start: MapPoint },
    Marquee { start: MapPoint, current: MapPoint },
    Reshape { selection: Selection, start: MapPoint, base: Event, keeping_smooth: bool },
    AddBend { selection: Selection, grabbed: MapPoint, start: MapPoint, base: Event },
    BendLeg { from: ControlID, to: ControlID, grabbed: MapPoint, base: Event },
    PrintArea { start: MapPoint, current: MapPoint },
    MaskShape { shape: MaskShapeKind, start: MapPoint, current: MapPoint },
    Vertex { current: MapPoint, tolerance: f64 },
    Trace,
    CustomMove { id: CustomObjectID, start: MapPoint, base: Event },
    CustomVertex { id: CustomObjectID, vertex: usize, base: Event },
    PrintAreaEdit { hit: PrintAreaHit, area: MapRect, start: MapPoint, base: Event },
    DescriptionMove { start: MapPoint, base: Event },
    WindowCenter { sheet: SheetID, window: SheetWindowID, start: MapPoint, center: MapPoint },
    WindowEdge { sheet: SheetID, window: SheetWindowID, horizontal: bool },
    Later(LaterCall),
}

impl Gesture {
    pub fn bends_leg(&self) -> bool {
        match self {
            Gesture::AddBend { .. } | Gesture::BendLeg { .. } | Gesture::Reshape { .. } => true,
            Gesture::Move { selection: Selection::Bend { .. }, .. } => true,
            Gesture::Move { .. }
            | Gesture::Pan
            | Gesture::MoveGroup { .. }
            | Gesture::Duplicate { .. }
            | Gesture::Marquee { .. }
            | Gesture::PrintArea { .. }
            | Gesture::MaskShape { .. }
            | Gesture::Vertex { .. }
            | Gesture::Trace
            | Gesture::CustomMove { .. }
            | Gesture::CustomVertex { .. }
            | Gesture::PrintAreaEdit { .. }
            | Gesture::DescriptionMove { .. }
            | Gesture::WindowCenter { .. }
            | Gesture::WindowEdge { .. }
            | Gesture::Later(_) => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PageMessage {
    Info(String),
    Failure(String),
}
