use omstr_edit::custom_editing::CustomSymbolKindReading;
use omstr_edit::document_state::DocumentState;
use omstr_edit::later_stage::RegistrationSession;
use omstr_edit::press_rules::Stage;
use omstr_edit::tool::{MaskShapeKind, SpecialSymbols, Tool};
use omstr_model::course_mask::MaskEditOperation;
use omstr_model::custom_objects::{CustomSymbol, CustomSymbolID};
use omstr_model::event::{ControlKind, UnderlayID};
use omstr_model::symbology::CourseSymbolID;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DockSlot {
    Select,
    Register,
    LatLong,
    Control,
    Start,
    Finish,
    MapExchange,
    MapIssue,
    Curve,
    Gap,
    MarkedRoute,
    AddWhite,
    RemoveWhite,
    Special,
    Custom,
    PrintArea,
    DescriptionTable,
    Window,
}

pub const PAPER_DOCK_SLOTS: [DockSlot; 2] = [DockSlot::Select, DockSlot::Window];

impl DockSlot {
    pub const ALL: [DockSlot; 18] = [
        DockSlot::Select,
        DockSlot::Register,
        DockSlot::LatLong,
        DockSlot::Control,
        DockSlot::Start,
        DockSlot::Finish,
        DockSlot::MapExchange,
        DockSlot::MapIssue,
        DockSlot::Curve,
        DockSlot::Gap,
        DockSlot::MarkedRoute,
        DockSlot::AddWhite,
        DockSlot::RemoveWhite,
        DockSlot::Special,
        DockSlot::Custom,
        DockSlot::PrintArea,
        DockSlot::DescriptionTable,
        DockSlot::Window,
    ];

    pub fn of_stage(stage: Stage) -> &'static [DockSlot] {
        match stage {
            Stage::Map => &[DockSlot::Select, DockSlot::Register, DockSlot::LatLong],
            Stage::Course => &[
                DockSlot::Select,
                DockSlot::Control,
                DockSlot::Start,
                DockSlot::Finish,
                DockSlot::MapExchange,
                DockSlot::MapIssue,
                DockSlot::Curve,
                DockSlot::Gap,
                DockSlot::MarkedRoute,
            ],
            Stage::WhiteAndSpecial => &[DockSlot::Select, DockSlot::AddWhite, DockSlot::RemoveWhite, DockSlot::Special, DockSlot::Custom],
            Stage::Output => &[DockSlot::Select, DockSlot::PrintArea, DockSlot::DescriptionTable],
        }
    }

    pub fn shown(state: &DocumentState) -> &'static [DockSlot] {
        if state.is_paper() {
            &PAPER_DOCK_SLOTS
        } else {
            DockSlot::of_stage(state.stage())
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            DockSlot::Select => "select",
            DockSlot::Register => "register",
            DockSlot::LatLong => "latLong",
            DockSlot::Control => "control",
            DockSlot::Start => "start",
            DockSlot::Finish => "finish",
            DockSlot::MapExchange => "mapExchange",
            DockSlot::MapIssue => "mapIssue",
            DockSlot::Curve => "curve",
            DockSlot::Gap => "gap",
            DockSlot::MarkedRoute => "markedRoute",
            DockSlot::AddWhite => "addWhite",
            DockSlot::RemoveWhite => "removeWhite",
            DockSlot::Special => "special",
            DockSlot::Custom => "custom",
            DockSlot::PrintArea => "printArea",
            DockSlot::DescriptionTable => "descriptionTable",
            DockSlot::Window => "window",
        }
    }

    pub fn named(name: &str) -> Option<DockSlot> {
        DockSlot::ALL.into_iter().find(|slot| slot.name() == name)
    }

    pub fn key(self) -> char {
        match self {
            DockSlot::Select => 'V',
            DockSlot::Register => 'R',
            DockSlot::LatLong => 'L',
            DockSlot::Control => 'C',
            DockSlot::Start => 'S',
            DockSlot::Finish => 'F',
            DockSlot::MapExchange => 'X',
            DockSlot::MapIssue => 'I',
            DockSlot::Curve => 'U',
            DockSlot::Gap => 'G',
            DockSlot::MarkedRoute => 'M',
            DockSlot::AddWhite => 'W',
            DockSlot::RemoveWhite => 'E',
            DockSlot::Special => 'P',
            DockSlot::Custom => 'K',
            DockSlot::PrintArea => 'A',
            DockSlot::DescriptionTable => 'D',
            DockSlot::Window => 'O',
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            DockSlot::Select => "選ぶ",
            DockSlot::Register => "位置合わせ",
            DockSlot::LatLong => "緯度経度",
            DockSlot::Control => "コントロール",
            DockSlot::Start => "スタート",
            DockSlot::Finish => "ゴール",
            DockSlot::MapExchange => "地図交換",
            DockSlot::MapIssue => "地図受け取り",
            DockSlot::Curve => "曲線",
            DockSlot::Gap => "線を切る",
            DockSlot::MarkedRoute => "マーク",
            DockSlot::AddWhite => "白を足す",
            DockSlot::RemoveWhite => "白を消す",
            DockSlot::Special => "特設",
            DockSlot::Custom => "カスタム",
            DockSlot::PrintArea => "印刷範囲",
            DockSlot::DescriptionTable => "定義表",
            DockSlot::Window => "窓",
        }
    }

    pub fn title(self) -> String {
        format!("{}（{}）", self.label(), self.key())
    }

    pub fn has_list(self) -> bool {
        matches!(self, DockSlot::AddWhite | DockSlot::RemoveWhite | DockSlot::Special | DockSlot::Custom)
    }

    pub fn holds(self, tool: &Tool) -> bool {
        match (self, tool) {
            (DockSlot::Select, Tool::Select)
            | (DockSlot::Register, Tool::Register)
            | (DockSlot::LatLong, Tool::GeoreferencePoint)
            | (DockSlot::Control, Tool::Add(ControlKind::Control))
            | (DockSlot::Start, Tool::Add(ControlKind::Start))
            | (DockSlot::Finish, Tool::Add(ControlKind::Finish))
            | (DockSlot::MapExchange, Tool::Add(ControlKind::MapExchange))
            | (DockSlot::MapIssue, Tool::Add(ControlKind::MapIssue))
            | (DockSlot::Curve, Tool::Curve)
            | (DockSlot::Gap, Tool::Gap)
            | (DockSlot::MarkedRoute, Tool::MarkedRoute)
            | (DockSlot::Special, Tool::Special(_))
            | (DockSlot::Custom, Tool::Custom(_, _))
            | (DockSlot::PrintArea, Tool::PrintArea)
            | (DockSlot::DescriptionTable, Tool::DescriptionTable)
            | (DockSlot::Window, Tool::Window) => true,
            (DockSlot::AddWhite, Tool::MaskEdit(operation, _)) => operation.adds(),
            (DockSlot::RemoveWhite, Tool::MaskEdit(operation, _)) => !operation.adds(),
            _ => false,
        }
    }

    pub fn of_tool(tool: &Tool) -> Option<DockSlot> {
        DockSlot::ALL.into_iter().find(|slot| slot.holds(tool))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DockChoices {
    pub white_shape: MaskShapeKind,
    pub white_range: bool,
    pub special: CourseSymbolID,
    pub custom: Option<CustomSymbolID>,
}

impl Default for DockChoices {
    fn default() -> DockChoices {
        DockChoices { white_shape: MaskShapeKind::Rectangle, white_range: false, special: SpecialSymbols::ALL[0], custom: None }
    }
}

impl DockChoices {
    pub fn operation(&self, adding: bool) -> MaskEditOperation {
        match (adding, self.white_range) {
            (true, false) => MaskEditOperation::AddWhite,
            (false, false) => MaskEditOperation::RemoveWhite,
            (true, true) => MaskEditOperation::AddToWhiteRange,
            (false, true) => MaskEditOperation::RemoveFromWhiteRange,
        }
    }
}

fn registration_candidate(state: &DocumentState) -> Option<UnderlayID> {
    let event = state.event();
    event.underlays.iter().find(|underlay| Some(&underlay.id) != event.reference_underlay_id.as_ref()).map(|underlay| underlay.id.clone())
}

fn chosen_custom_symbol<'e>(state: &'e DocumentState, choices: &DockChoices) -> Option<&'e CustomSymbol> {
    let symbols = &state.event().custom.symbols;
    symbols.iter().find(|symbol| Some(&symbol.id) == choices.custom.as_ref()).or_else(|| symbols.first())
}

pub fn tool_for(slot: DockSlot, state: &DocumentState, choices: &DockChoices) -> Option<Tool> {
    match slot {
        DockSlot::Select => Some(Tool::Select),
        DockSlot::Register => registration_candidate(state).map(|_| Tool::Register),
        DockSlot::LatLong => Some(Tool::GeoreferencePoint),
        DockSlot::Control => Some(Tool::Add(ControlKind::Control)),
        DockSlot::Start => Some(Tool::Add(ControlKind::Start)),
        DockSlot::Finish => Some(Tool::Add(ControlKind::Finish)),
        DockSlot::MapExchange => Some(Tool::Add(ControlKind::MapExchange)),
        DockSlot::MapIssue => Some(Tool::Add(ControlKind::MapIssue)),
        DockSlot::Curve => Some(Tool::Curve),
        DockSlot::Gap => Some(Tool::Gap),
        DockSlot::MarkedRoute => Some(Tool::MarkedRoute),
        DockSlot::AddWhite => Some(Tool::MaskEdit(choices.operation(true), choices.white_shape)),
        DockSlot::RemoveWhite => Some(Tool::MaskEdit(choices.operation(false), choices.white_shape)),
        DockSlot::Special => Some(Tool::Special(choices.special)),
        DockSlot::Custom => chosen_custom_symbol(state, choices).map(|symbol| Tool::Custom(symbol.id.clone(), symbol.kind.shape())),
        DockSlot::PrintArea => Some(Tool::PrintArea),
        DockSlot::DescriptionTable => Some(Tool::DescriptionTable),
        DockSlot::Window => Some(Tool::Window),
    }
}

pub fn choose(slot: DockSlot, state: &mut DocumentState, choices: &DockChoices) -> Option<&'static str> {
    match slot {
        DockSlot::Register => {
            let Some(id) = registration_candidate(state) else { return Some("位置を合わせる下絵がありません。基準の地図のほかに下絵を足してください") };
            if state.registration().map(|session| &session.underlay) != Some(&id) {
                state.start_registration(RegistrationSession::new(id));
            }
            None
        }
        DockSlot::Custom if chosen_custom_symbol(state, choices).is_none() => Some("カスタムの記号がまだありません。「カスタム」のページで記号を作ってください"),
        _ => {
            if let Some(next) = tool_for(slot, state, choices) {
                state.set_tool(next);
            }
            None
        }
    }
}

pub fn choose_white(adding: bool, shape: Option<MaskShapeKind>, range: Option<bool>, state: &mut DocumentState, choices: &mut DockChoices) {
    if let Some(shape) = shape {
        choices.white_shape = shape;
    }
    if let Some(range) = range {
        choices.white_range = range;
    }
    state.set_tool(Tool::MaskEdit(choices.operation(adding), choices.white_shape));
}

pub fn pin(slot: DockSlot, state: &mut DocumentState, choices: &DockChoices) -> Option<&'static str> {
    let failure = choose(slot, state, choices);
    let tool = state.tool().clone();
    if DockSlot::of_tool(&tool) == Some(slot) && tool.is_one_shot() {
        state.pin_tool(tool);
    }
    failure
}

pub fn press_key(key: char, state: &mut DocumentState, choices: &DockChoices) -> Option<Option<&'static str>> {
    let key = key.to_uppercase().next()?;
    let slot = DockSlot::shown(state).iter().copied().find(|slot| slot.key() == key)?;
    Some(choose(slot, state, choices))
}

pub fn is_georeferenced(state: &DocumentState) -> bool {
    event_is_georeferenced(state.event())
}

pub fn event_is_georeferenced(event: &omstr_model::event::Event) -> bool {
    match event.georeferencing.mode {
        omstr_model::georeferencing::GeoreferenceMode::Automatic => event.automatic_georeferencer().is_ok(),
        omstr_model::georeferencing::GeoreferenceMode::Manual => event.manual_georeference().is_ok(),
    }
}
