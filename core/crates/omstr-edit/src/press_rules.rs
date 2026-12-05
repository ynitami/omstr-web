#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Stage {
    Map = 1,
    Course = 2,
    WhiteAndSpecial = 3,
    Output = 4,
}

impl Stage {
    pub const ALL: [Stage; 4] = [Stage::Map, Stage::Course, Stage::WhiteAndSpecial, Stage::Output];

    pub fn ordinal(self) -> usize {
        match self {
            Stage::Map => 0,
            Stage::Course => 1,
            Stage::WhiteAndSpecial => 2,
            Stage::Output => 3,
        }
    }

    pub fn raw_value(self) -> i64 {
        self as i64
    }

    pub fn title(self) -> &'static str {
        match self {
            Stage::Map => "地図",
            Stage::Course => "コース",
            Stage::WhiteAndSpecial => "白と特設",
            Stage::Output => "出力",
        }
    }

    pub fn numbered_title(self) -> String {
        format!("{} {}", self.raw_value(), self.title())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LegTool {
    Curve,
    Gap,
    MarkedRoute,
}

impl LegTool {
    pub const ALL: [LegTool; 3] = [LegTool::Curve, LegTool::Gap, LegTool::MarkedRoute];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PressTool {
    Select,
    Register,
    LatLong,
    Control,
    CoursePoint,
    Leg(LegTool),
    MapPoint,
    VertexLine,
    VertexArea,
    DragShape,
    PrintArea,
    DescriptionTable,
}

impl PressTool {
    pub const ALL: [PressTool; 14] = [
        PressTool::Select,
        PressTool::Register,
        PressTool::LatLong,
        PressTool::Control,
        PressTool::CoursePoint,
        PressTool::Leg(LegTool::Curve),
        PressTool::Leg(LegTool::Gap),
        PressTool::Leg(LegTool::MarkedRoute),
        PressTool::MapPoint,
        PressTool::VertexLine,
        PressTool::VertexArea,
        PressTool::DragShape,
        PressTool::PrintArea,
        PressTool::DescriptionTable,
    ];

    pub fn ordinal(self) -> usize {
        match self {
            PressTool::Select => 0,
            PressTool::Register => 1,
            PressTool::LatLong => 2,
            PressTool::Control => 3,
            PressTool::CoursePoint => 4,
            PressTool::Leg(LegTool::Curve) => 5,
            PressTool::Leg(LegTool::Gap) => 6,
            PressTool::Leg(LegTool::MarkedRoute) => 7,
            PressTool::MapPoint => 8,
            PressTool::VertexLine => 9,
            PressTool::VertexArea => 10,
            PressTool::DragShape => 11,
            PressTool::PrintArea => 12,
            PressTool::DescriptionTable => 13,
        }
    }

    pub fn stage(self) -> Option<Stage> {
        match self {
            PressTool::Select => None,
            PressTool::Register | PressTool::LatLong => Some(Stage::Map),
            PressTool::Control | PressTool::CoursePoint | PressTool::Leg(_) => Some(Stage::Course),
            PressTool::MapPoint | PressTool::VertexLine | PressTool::VertexArea | PressTool::DragShape => Some(Stage::WhiteAndSpecial),
            PressTool::PrintArea | PressTool::DescriptionTable => Some(Stage::Output),
        }
    }

    pub fn belongs_to(self, stage: Stage) -> bool {
        self.stage().is_none_or(|own| own == stage)
    }

    pub fn draws_by_vertex(self) -> bool {
        self == PressTool::VertexLine || self == PressTool::VertexArea
    }

    pub fn draws_by_dragging(self) -> bool {
        self.draws_by_vertex() || self == PressTool::DragShape || self == PressTool::PrintArea
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PressTarget {
    Empty,
    Control,
    Number,
    PoolControl,
    Leg,
    LegPlus,
    Bend,
    Handle,
    Special,
    CustomObject,
    CustomVertex,
    MaskEditRegion,
    PrintFrame,
    PrintHandle,
    DescriptionTable,
    FirstVertex,
    LastVertex,
    OtherBranch,
    WindowLine,
    WindowTag,
    WindowCenter,
    WindowEdge,
    SplitTag,
    TraceEnd,
}

impl PressTarget {
    pub const ALL: [PressTarget; 24] = [
        PressTarget::Empty,
        PressTarget::Control,
        PressTarget::Number,
        PressTarget::PoolControl,
        PressTarget::Leg,
        PressTarget::LegPlus,
        PressTarget::Bend,
        PressTarget::Handle,
        PressTarget::Special,
        PressTarget::CustomObject,
        PressTarget::CustomVertex,
        PressTarget::MaskEditRegion,
        PressTarget::PrintFrame,
        PressTarget::PrintHandle,
        PressTarget::DescriptionTable,
        PressTarget::FirstVertex,
        PressTarget::LastVertex,
        PressTarget::OtherBranch,
        PressTarget::WindowLine,
        PressTarget::WindowTag,
        PressTarget::WindowCenter,
        PressTarget::WindowEdge,
        PressTarget::SplitTag,
        PressTarget::TraceEnd,
    ];

    pub fn ordinal(self) -> usize {
        match self {
            PressTarget::Empty => 0,
            PressTarget::Control => 1,
            PressTarget::Number => 2,
            PressTarget::PoolControl => 3,
            PressTarget::Leg => 4,
            PressTarget::LegPlus => 5,
            PressTarget::Bend => 6,
            PressTarget::Handle => 7,
            PressTarget::Special => 8,
            PressTarget::CustomObject => 9,
            PressTarget::CustomVertex => 10,
            PressTarget::MaskEditRegion => 11,
            PressTarget::PrintFrame => 12,
            PressTarget::PrintHandle => 13,
            PressTarget::DescriptionTable => 14,
            PressTarget::FirstVertex => 15,
            PressTarget::LastVertex => 16,
            PressTarget::OtherBranch => 17,
            PressTarget::WindowLine => 18,
            PressTarget::WindowTag => 19,
            PressTarget::WindowCenter => 20,
            PressTarget::WindowEdge => 21,
            PressTarget::SplitTag => 22,
            PressTarget::TraceEnd => 23,
        }
    }

    pub fn is_window(self) -> bool {
        [PressTarget::WindowLine, PressTarget::WindowTag, PressTarget::WindowCenter, PressTarget::WindowEdge].contains(&self)
    }

    pub fn can_join_group(self) -> bool {
        self == PressTarget::Control || self == PressTarget::PoolControl || self == PressTarget::Special
    }

    pub fn stage(self) -> Option<Stage> {
        match self {
            PressTarget::Empty | PressTarget::MaskEditRegion | PressTarget::FirstVertex | PressTarget::LastVertex => None,
            PressTarget::Control
            | PressTarget::Number
            | PressTarget::PoolControl
            | PressTarget::Leg
            | PressTarget::LegPlus
            | PressTarget::Bend
            | PressTarget::Handle
            | PressTarget::OtherBranch
            | PressTarget::SplitTag
            | PressTarget::TraceEnd => Some(Stage::Course),
            PressTarget::Special | PressTarget::CustomObject | PressTarget::CustomVertex => Some(Stage::WhiteAndSpecial),
            PressTarget::PrintFrame
            | PressTarget::PrintHandle
            | PressTarget::DescriptionTable
            | PressTarget::WindowLine
            | PressTarget::WindowTag
            | PressTarget::WindowCenter
            | PressTarget::WindowEdge => Some(Stage::Output),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PressGesture {
    Click,
    Drag,
}

impl PressGesture {
    pub const ALL: [PressGesture; 2] = [PressGesture::Click, PressGesture::Drag];

    pub fn ordinal(self) -> usize {
        match self {
            PressGesture::Click => 0,
            PressGesture::Drag => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct PressModifiers {
    raw_value: u8,
}

impl PressModifiers {
    pub const NONE: PressModifiers = PressModifiers { raw_value: 0 };
    pub const SHIFT: PressModifiers = PressModifiers { raw_value: 1 };
    pub const OPTION: PressModifiers = PressModifiers { raw_value: 2 };
    pub const SPACE: PressModifiers = PressModifiers { raw_value: 4 };

    pub fn from_raw_value(raw_value: u8) -> PressModifiers {
        PressModifiers { raw_value: raw_value & 7 }
    }

    pub fn raw_value(self) -> u8 {
        self.raw_value
    }

    pub fn contains(self, other: PressModifiers) -> bool {
        self.raw_value & other.raw_value == other.raw_value
    }

    pub fn all_combinations() -> Vec<PressModifiers> {
        (0..8).map(PressModifiers::from_raw_value).collect()
    }
}

impl std::ops::BitOr for PressModifiers {
    type Output = PressModifiers;
    fn bitor(self, other: PressModifiers) -> PressModifiers {
        PressModifiers { raw_value: self.raw_value | other.raw_value }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SectionCardAction {
    Add,
    Extend,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SectionCardRefusal {
    InsideSection,
    OffMainLine,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SectionCardButton {
    AddSection,
    ExtendSection,
    Unavailable(SectionCardAction, SectionCardRefusal),
}

impl SectionCardButton {
    pub fn action(self) -> SectionCardAction {
        match self {
            SectionCardButton::AddSection => SectionCardAction::Add,
            SectionCardButton::ExtendSection => SectionCardAction::Extend,
            SectionCardButton::Unavailable(action, _) => action,
        }
    }

    pub fn refusal(self) -> Option<SectionCardRefusal> {
        match self {
            SectionCardButton::Unavailable(_, refusal) => Some(refusal),
            SectionCardButton::AddSection | SectionCardButton::ExtendSection => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PressRefusal {
    NeedsLeg,
    NeedsLegOrTrace,
    DragToDraw,
    DragToMoveTable,
    DragToEditPrintArea,
    DragToContinueTrace,
    SpaceHeld,
}

impl PressRefusal {
    pub const ALL: [PressRefusal; 7] = [
        PressRefusal::NeedsLeg,
        PressRefusal::NeedsLegOrTrace,
        PressRefusal::DragToDraw,
        PressRefusal::DragToMoveTable,
        PressRefusal::DragToEditPrintArea,
        PressRefusal::DragToContinueTrace,
        PressRefusal::SpaceHeld,
    ];

    pub fn reason(self) -> &'static str {
        match self {
            PressRefusal::NeedsLeg => "レッグを押してください",
            PressRefusal::NeedsLegOrTrace => "レッグを押すか、コントロールから引いてなぞってください",
            PressRefusal::DragToDraw => "ドラッグして描きます",
            PressRefusal::DragToMoveTable => "定義表は引いて動かします",
            PressRefusal::DragToEditPrintArea => "枠の辺や丸いつまみを引くと大きさが、枠の中を引くと位置が変わります",
            PressRefusal::DragToContinueTrace => "続けて引くか、Esc でやめます（コントロールを動かすときは「選ぶ」で引きます）",
            PressRefusal::SpaceHeld => "Space を押している間は地図を動かします",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PressAction {
    Place,
    AddToCourse,
    AddVertex,
    FinishDrawing,
    CloseDrawing,
    Draw,
    SelectAndOpenCard,
    Select,
    Move,
    Reshape,
    AddBend,
    InsertBend,
    Trace,
    ContinueTrace,
    EditLeg,
    Pan,
    Marquee,
    ToggleInSelection,
    Duplicate,
    CloseCard,
    Deselect,
    OtherStageCard(Stage),
    SectionCard(SectionCardButton),
    ShowBranch,
    SelectWindow,
    Nothing(PressRefusal),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Press {
    pub stage: Stage,
    pub tool: PressTool,
    pub target: PressTarget,
    pub gesture: PressGesture,
    pub modifiers: PressModifiers,
    pub card_open: bool,
    pub drawing: bool,
    pub all_controls: bool,
    pub section_selected: bool,
    pub leg_touches_section: bool,
    pub leg_inside_section: bool,
    pub leg_off_main_line: bool,
    pub leg_has_bends: bool,
}

impl Press {
    pub fn new(stage: Stage, tool: PressTool, target: PressTarget, gesture: PressGesture) -> Press {
        Press {
            stage,
            tool,
            target,
            gesture,
            modifiers: PressModifiers::NONE,
            card_open: false,
            drawing: false,
            all_controls: false,
            section_selected: false,
            leg_touches_section: false,
            leg_inside_section: false,
            leg_off_main_line: false,
            leg_has_bends: false,
        }
    }

    pub fn action(&self) -> PressAction {
        if self.modifiers.contains(PressModifiers::SPACE) {
            return if self.gesture == PressGesture::Drag { PressAction::Pan } else { PressAction::Nothing(PressRefusal::SpaceHeld) };
        }
        if self.drawing && self.tool.draws_by_vertex() {
            return self.drawing_action();
        }
        if self.stage == Stage::WhiteAndSpecial && self.tool == PressTool::Select {
            if let Some(action) = self.selected_leg_action_in_white_stage() {
                return action;
            }
        }
        let target = self.resolved_target();
        if let Some(owner) = target.stage() {
            if owner != self.stage {
                return if self.gesture == PressGesture::Click { PressAction::OtherStageCard(owner) } else { PressAction::Pan };
            }
        }
        match self.gesture {
            PressGesture::Click => self.click_action(target),
            PressGesture::Drag => self.drag_action(target),
        }
    }

    fn selected_leg_action_in_white_stage(&self) -> Option<PressAction> {
        let click = self.gesture == PressGesture::Click;
        match self.target {
            PressTarget::Leg => Some(if click { PressAction::SectionCard(self.section_button()) } else { PressAction::Pan }),
            PressTarget::LegPlus => Some(if click { PressAction::InsertBend } else { PressAction::AddBend }),
            PressTarget::Bend | PressTarget::Handle => Some(if click { PressAction::Select } else { PressAction::Reshape }),
            _ => None,
        }
    }

    fn section_button(&self) -> SectionCardButton {
        let action =
            if self.section_selected && self.leg_touches_section { SectionCardAction::Extend } else { SectionCardAction::Add };
        if self.leg_off_main_line {
            return SectionCardButton::Unavailable(action, SectionCardRefusal::OffMainLine);
        }
        if action == SectionCardAction::Extend {
            return SectionCardButton::ExtendSection;
        }
        if self.leg_inside_section {
            SectionCardButton::Unavailable(SectionCardAction::Add, SectionCardRefusal::InsideSection)
        } else {
            SectionCardButton::AddSection
        }
    }

    fn drawing_action(&self) -> PressAction {
        if self.gesture != PressGesture::Click {
            return PressAction::Draw;
        }
        match self.target {
            PressTarget::FirstVertex if self.tool == PressTool::VertexArea => PressAction::CloseDrawing,
            PressTarget::LastVertex if self.tool == PressTool::VertexArea => PressAction::CloseDrawing,
            PressTarget::LastVertex => PressAction::FinishDrawing,
            _ => PressAction::AddVertex,
        }
    }

    fn resolved_target(&self) -> PressTarget {
        let target = self.target_for_tool();
        if self.tool != PressTool::Select {
            if let Some(owner) = target.stage() {
                if owner != self.stage {
                    return PressTarget::Empty;
                }
            }
        }
        target
    }

    fn target_for_tool(&self) -> PressTarget {
        let target = self.target;
        match (self.tool, target) {
            (_, PressTarget::FirstVertex) | (_, PressTarget::LastVertex) | (_, PressTarget::MaskEditRegion) => PressTarget::Empty,
            (PressTool::PrintArea, PressTarget::PrintFrame) | (PressTool::PrintArea, PressTarget::PrintHandle) => target,
            (PressTool::PrintArea, _) => PressTarget::Empty,
            (PressTool::DescriptionTable, PressTarget::DescriptionTable) => target,
            (PressTool::DescriptionTable, _) => PressTarget::Empty,
            (_, PressTarget::PrintFrame) | (_, PressTarget::PrintHandle) => PressTarget::Empty,
            (PressTool::Select, _) if target.is_window() => target,
            (_, _) if target.is_window() => PressTarget::Empty,
            (PressTool::Select, PressTarget::OtherBranch) | (PressTool::Select, PressTarget::SplitTag) => target,
            (_, PressTarget::OtherBranch) | (_, PressTarget::SplitTag) => PressTarget::Empty,
            (_, PressTarget::PoolControl) if self.all_controls => PressTarget::Control,
            (PressTool::Leg(LegTool::Curve), PressTarget::PoolControl) => PressTarget::Empty,
            (PressTool::Select, PressTarget::CustomVertex) => target,
            (_, PressTarget::CustomVertex) => PressTarget::CustomObject,
            (PressTool::Leg(LegTool::Curve), PressTarget::TraceEnd) => target,
            (_, PressTarget::TraceEnd) => PressTarget::Empty,
            (PressTool::Leg(LegTool::Gap), PressTarget::LegPlus) | (PressTool::Leg(LegTool::MarkedRoute), PressTarget::LegPlus) => {
                PressTarget::Leg
            }
            _ => target,
        }
    }

    fn click_action(&self, target: PressTarget) -> PressAction {
        if self.tool == PressTool::Select && self.modifiers.contains(PressModifiers::SHIFT) && target.can_join_group() {
            return PressAction::ToggleInSelection;
        }
        match target {
            PressTarget::Empty => {
                if self.card_open {
                    return PressAction::CloseCard;
                }
                match self.tool {
                    PressTool::Select => PressAction::Deselect,
                    PressTool::Control | PressTool::CoursePoint | PressTool::MapPoint | PressTool::Register | PressTool::LatLong => {
                        PressAction::Place
                    }
                    PressTool::VertexLine | PressTool::VertexArea => PressAction::AddVertex,
                    PressTool::Leg(LegTool::Curve) => PressAction::Nothing(PressRefusal::NeedsLegOrTrace),
                    PressTool::Leg(_) => PressAction::Nothing(PressRefusal::NeedsLeg),
                    PressTool::DragShape | PressTool::PrintArea => PressAction::Nothing(PressRefusal::DragToDraw),
                    PressTool::DescriptionTable => PressAction::Nothing(PressRefusal::DragToMoveTable),
                }
            }
            PressTarget::PoolControl => {
                if self.tool == PressTool::Control {
                    PressAction::AddToCourse
                } else {
                    PressAction::SelectAndOpenCard
                }
            }
            PressTarget::Control
            | PressTarget::Number
            | PressTarget::Special
            | PressTarget::CustomObject
            | PressTarget::CustomVertex
            | PressTarget::SplitTag => PressAction::SelectAndOpenCard,
            PressTarget::Leg => {
                if matches!(self.tool, PressTool::Leg(_)) {
                    PressAction::EditLeg
                } else {
                    PressAction::SelectAndOpenCard
                }
            }
            PressTarget::LegPlus => PressAction::InsertBend,
            PressTarget::TraceEnd => PressAction::Nothing(PressRefusal::DragToContinueTrace),
            PressTarget::OtherBranch => PressAction::ShowBranch,
            PressTarget::Bend | PressTarget::Handle => PressAction::Select,
            PressTarget::PrintFrame | PressTarget::PrintHandle => PressAction::Nothing(PressRefusal::DragToEditPrintArea),
            PressTarget::DescriptionTable => PressAction::Nothing(PressRefusal::DragToMoveTable),
            PressTarget::WindowLine | PressTarget::WindowTag | PressTarget::WindowCenter | PressTarget::WindowEdge => PressAction::SelectWindow,
            PressTarget::MaskEditRegion | PressTarget::FirstVertex | PressTarget::LastVertex => PressAction::Deselect,
        }
    }

    fn drag_action(&self, target: PressTarget) -> PressAction {
        if self.modifiers.contains(PressModifiers::OPTION) && target.can_join_group() {
            return PressAction::Duplicate;
        }
        match target {
            PressTarget::Empty => {
                if self.tool == PressTool::Select && self.modifiers.contains(PressModifiers::SHIFT) {
                    return PressAction::Marquee;
                }
                if self.tool.draws_by_dragging() {
                    PressAction::Draw
                } else {
                    PressAction::Pan
                }
            }
            PressTarget::Control | PressTarget::PoolControl => {
                if self.tool == PressTool::Leg(LegTool::Curve) {
                    PressAction::Trace
                } else {
                    PressAction::Move
                }
            }
            PressTarget::Number | PressTarget::Special | PressTarget::CustomObject | PressTarget::PrintFrame | PressTarget::DescriptionTable => {
                PressAction::Move
            }
            PressTarget::Leg => {
                if self.tool != PressTool::Leg(LegTool::Curve) {
                    return PressAction::Pan;
                }
                if self.leg_has_bends {
                    PressAction::AddBend
                } else {
                    PressAction::EditLeg
                }
            }
            PressTarget::TraceEnd => PressAction::ContinueTrace,
            PressTarget::LegPlus => PressAction::AddBend,
            PressTarget::Bend | PressTarget::Handle | PressTarget::CustomVertex | PressTarget::PrintHandle | PressTarget::WindowEdge => {
                PressAction::Reshape
            }
            PressTarget::WindowCenter => PressAction::Move,
            PressTarget::MaskEditRegion
            | PressTarget::FirstVertex
            | PressTarget::LastVertex
            | PressTarget::OtherBranch
            | PressTarget::WindowLine
            | PressTarget::WindowTag
            | PressTarget::SplitTag => PressAction::Pan,
        }
    }
}
