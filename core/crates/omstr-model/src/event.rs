use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::competition_class::CompetitionClass;
use crate::control_description::{ControlDescription, DescriptionInstruction, DescriptionPlacement};
use crate::course_mask::CourseMask;
use crate::course_splits::CourseSplit;
use crate::custom_objects::CustomLayers;
use crate::forking::{Fork, ForkID, Loop};
use crate::geodesy::GridReference;
use crate::georeferencing::Georeferencing;
use crate::north_lines::{DrawnNorthLines, NorthLineSymbols};
use crate::primitives::{AffineTransform2D, EntityID, MapPoint, MapRect};
use crate::relay::{Assignments, Competitor, Team};
use crate::sheet::PrintSheet;
use crate::symbol_hiding::UnderlaySymbolHiding;
use crate::symbology::CourseSymbolID;

pub enum UnderlayTag {}
pub enum ControlTag {}
pub enum CourseTag {}
pub enum CourseControlTag {}
pub enum LegTag {}
pub enum SpecialSymbolTag {}

pub type UnderlayID = EntityID<UnderlayTag>;
pub type ControlID = EntityID<ControlTag>;
pub type CourseID = EntityID<CourseTag>;
pub type CourseControlID = EntityID<CourseControlTag>;
pub type LegID = EntityID<LegTag>;
pub type SpecialSymbolID = EntityID<SpecialSymbolTag>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleSetReference {
    pub id: String,
    pub version: i64,
}

impl RuleSetReference {
    pub fn new(id: impl Into<String>, version: i64) -> Self {
        RuleSetReference { id: id.into(), version }
    }

    pub fn course_checks_version_one() -> Self {
        RuleSetReference::new("omstr.course-checks", 1)
    }

    pub fn current() -> Self {
        RuleSetReference::new("omstr.course-checks", 2)
    }

    pub fn crossing_only() -> Self {
        RuleSetReference::new("omstr.crossing", 1)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub date: Option<String>,
    pub map_scale: i64,
    #[serde(rename = "referenceUnderlayID", skip_serializing_if = "Option::is_none", default)]
    pub reference_underlay_id: Option<UnderlayID>,
    pub underlays: Vec<Underlay>,
    pub rule_set: RuleSetReference,
    pub controls: Vec<Control>,
    pub courses: Vec<Course>,
    pub special_symbols: Vec<SpecialSymbol>,
    pub georeferencing: Georeferencing,
    pub classes: Vec<CompetitionClass>,
    pub(crate) forks: Vec<Fork>,
    pub teams: Vec<Team>,
    pub competitors: Vec<Competitor>,
    pub assignments: Assignments,
    pub drawn_north_lines: DrawnNorthLines,
    pub custom: CustomLayers,
    pub sheets: Vec<PrintSheet>,
}

impl Event {
    pub fn new(name: impl Into<String>, map_scale: i64) -> Self {
        Event {
            name: name.into(),
            date: None,
            map_scale,
            reference_underlay_id: None,
            underlays: Vec::new(),
            rule_set: RuleSetReference::current(),
            controls: Vec::new(),
            courses: Vec::new(),
            special_symbols: Vec::new(),
            georeferencing: Georeferencing::default(),
            classes: Vec::new(),
            forks: Vec::new(),
            teams: Vec::new(),
            competitors: Vec::new(),
            assignments: Assignments::default(),
            drawn_north_lines: DrawnNorthLines::default(),
            custom: CustomLayers::default(),
            sheets: Vec::new(),
        }
    }

    pub fn forks(&self) -> &[Fork] {
        &self.forks
    }

    pub fn control(&self, id: &ControlID) -> Option<&Control> {
        self.controls.iter().find(|control| &control.id == id)
    }

    pub fn course(&self, id: &CourseID) -> Option<&Course> {
        self.courses.iter().find(|course| &course.id == id)
    }

    pub fn underlay(&self, id: &UnderlayID) -> Option<&Underlay> {
        self.underlays.iter().find(|underlay| &underlay.id == id)
    }

    pub fn leg(&self, from: &ControlID, to: &ControlID, course: &CourseID) -> Option<&Leg> {
        self.course(course)?.leg(from, to)
    }

    pub fn reference_underlay(&self) -> Option<&Underlay> {
        self.reference_underlay_id.as_ref().and_then(|id| self.underlay(id))
    }

    pub fn special_symbols_shown_on(&self, course: &CourseID) -> Vec<&SpecialSymbol> {
        self.special_symbols
            .iter()
            .filter(|symbol| symbol.courses.as_ref().is_none_or(|courses| courses.contains(course)))
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UnderlayKind {
    Ocad,
    Pdf,
    Image,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PurpleBlend {
    Insert,
    Multiply,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnderlayDisplay {
    pub dim_percent: f64,
    pub grayscale: bool,
}

impl Default for UnderlayDisplay {
    fn default() -> Self {
        UnderlayDisplay { dim_percent: 0.0, grayscale: false }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Correspondence {
    pub underlay: MapPoint,
    pub reference: MapPoint,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Underlay {
    pub id: UnderlayID,
    pub kind: UnderlayKind,
    pub relative_path: String,
    #[serde(with = "bookmark_base64", skip_serializing_if = "Option::is_none", default)]
    pub bookmark: Option<Vec<u8>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub content_hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub extent: Option<MapRect>,
    pub to_reference: AffineTransform2D,
    pub correspondences: Vec<Correspondence>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub lower_purple_position: Option<i64>,
    pub purple_blend: PurpleBlend,
    pub display: UnderlayDisplay,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub pdf_page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub pixels_per_millimetre: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub grid_reference: Option<GridReference>,
    pub north_line_symbols: NorthLineSymbols,
}

impl Underlay {
    pub fn new(id: UnderlayID, kind: UnderlayKind, relative_path: impl Into<String>) -> Self {
        Underlay {
            id,
            kind,
            relative_path: relative_path.into(),
            bookmark: None,
            content_hash: None,
            extent: None,
            to_reference: AffineTransform2D::IDENTITY,
            correspondences: Vec::new(),
            lower_purple_position: None,
            purple_blend: if kind == UnderlayKind::Ocad { PurpleBlend::Insert } else { PurpleBlend::Multiply },
            display: UnderlayDisplay::default(),
            pdf_page: if kind == UnderlayKind::Pdf { Some(0) } else { None },
            pixels_per_millimetre: None,
            grid_reference: None,
            north_line_symbols: NorthLineSymbols::Automatic,
        }
    }
}

mod bookmark_base64 {
    use base64::engine::general_purpose::STANDARD;
    use base64::Engine;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(bytes: &Option<Vec<u8>>, serializer: S) -> Result<S::Ok, S::Error> {
        match bytes {
            Some(bytes) => serializer.serialize_str(&STANDARD.encode(bytes)),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Vec<u8>>, D::Error> {
        match Option::<String>::deserialize(deserializer)? {
            Some(text) => STANDARD.decode(text).map(Some).map_err(serde::de::Error::custom),
            None => Ok(None),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ControlKind {
    Start,
    Control,
    Finish,
    MapIssue,
    MapExchange,
}

impl ControlKind {
    pub fn symbol(&self) -> CourseSymbolID {
        match self {
            ControlKind::Start => CourseSymbolID::Start,
            ControlKind::Control => CourseSymbolID::Control,
            ControlKind::Finish => CourseSymbolID::Finish,
            ControlKind::MapIssue => CourseSymbolID::MapIssuePoint,
            ControlKind::MapExchange => CourseSymbolID::MapExchange,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Control {
    pub id: ControlID,
    pub code: String,
    pub kind: ControlKind,
    pub position: MapPoint,
    pub similar_feature: bool,
    pub description: ControlDescription,
}

impl Control {
    pub fn new(id: ControlID, code: impl Into<String>, kind: ControlKind, position: MapPoint) -> Self {
        Control { id, code: code.into(), kind, position, similar_feature: false, description: ControlDescription::default() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CourseKind {
    Individual,
    RelayLeg,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AngleGap {
    pub start_degrees: f64,
    pub sweep_degrees: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CourseControl {
    pub id: CourseControlID,
    #[serde(rename = "controlID")]
    pub control_id: ControlID,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub number_offset: Option<MapPoint>,
    pub circle_gaps: Vec<AngleGap>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub instruction_after: Option<DescriptionInstruction>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub split: Option<CourseSplit>,
}

impl CourseControl {
    pub fn new(id: CourseControlID, control_id: ControlID) -> Self {
        CourseControl { id, control_id, number_offset: None, circle_gaps: Vec::new(), instruction_after: None, split: None }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CourseElement {
    Control(CourseControl),
    Fork(ForkID),
    Loop(Loop),
}

#[derive(Serialize, Deserialize)]
struct CourseElementWire {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    control: Option<CourseControl>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    fork: Option<ForkID>,
    #[serde(rename = "loop", skip_serializing_if = "Option::is_none", default)]
    loop_: Option<Loop>,
}

impl Serialize for CourseElement {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let wire = match self {
            CourseElement::Control(control) => CourseElementWire { control: Some(control.clone()), fork: None, loop_: None },
            CourseElement::Fork(fork) => CourseElementWire { control: None, fork: Some(fork.clone()), loop_: None },
            CourseElement::Loop(element) => CourseElementWire { control: None, fork: None, loop_: Some(element.clone()) },
        };
        wire.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for CourseElement {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = CourseElementWire::deserialize(deserializer)?;
        if let Some(control) = wire.control {
            Ok(CourseElement::Control(control))
        } else if let Some(fork) = wire.fork {
            Ok(CourseElement::Fork(fork))
        } else if let Some(element) = wire.loop_ {
            Ok(CourseElement::Loop(element))
        } else {
            Err(D::Error::missing_field("loop"))
        }
    }
}

impl CourseElement {
    pub fn control(&self) -> Option<&CourseControl> {
        match self {
            CourseElement::Control(control) => Some(control),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Course {
    pub id: CourseID,
    pub name: String,
    pub kind: CourseKind,
    pub print_scale: i64,
    pub symbol_size_percent: i64,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub print_area: Option<MapRect>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub climb: Option<f64>,
    pub elements: Vec<CourseElement>,
    pub legs: Vec<Leg>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub finish_instruction: Option<DescriptionInstruction>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub description_placement: Option<DescriptionPlacement>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub mask: Option<CourseMask>,
    pub symbol_hiding: Vec<UnderlaySymbolHiding>,
    pub omits_north_lines: bool,
    pub draws_whole_map_in_circles: bool,
}

impl Course {
    pub const FULL_SYMBOL_SIZE_PERCENT: i64 = 100;
    pub const SYMBOL_SIZE_PERCENT_RANGE: std::ops::RangeInclusive<i64> = 50..=200;

    pub fn new(id: CourseID, name: impl Into<String>, print_scale: i64) -> Self {
        Course {
            id,
            name: name.into(),
            kind: CourseKind::Individual,
            print_scale,
            symbol_size_percent: Course::FULL_SYMBOL_SIZE_PERCENT,
            print_area: None,
            climb: None,
            elements: Vec::new(),
            legs: Vec::new(),
            finish_instruction: None,
            description_placement: None,
            mask: None,
            symbol_hiding: Vec::new(),
            omits_north_lines: false,
            draws_whole_map_in_circles: false,
        }
    }

    pub fn course_controls(&self) -> Vec<&CourseControl> {
        self.elements.iter().filter_map(CourseElement::control).collect()
    }

    pub fn leg(&self, from: &ControlID, to: &ControlID) -> Option<&Leg> {
        self.legs.iter().find(|leg| &leg.from == from && &leg.to == to)
    }

    pub fn has_forking_elements(&self) -> bool {
        self.elements.iter().any(|element| element.control().is_none())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LengthMeasure {
    Straight,
    AlongPath,
}

#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct LegSegment {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub control1: Option<MapPoint>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub control2: Option<MapPoint>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub bend: Option<MapPoint>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LegGap {
    pub start: f64,
    pub length: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkedSpan {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub from_bend: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub to_bend: Option<i64>,
}

impl MarkedSpan {
    pub const WHOLE_LEG: MarkedSpan = MarkedSpan { from_bend: None, to_bend: None };
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Leg {
    pub id: LegID,
    pub from: ControlID,
    pub to: ControlID,
    pub shape: Vec<LegSegment>,
    pub gaps: Vec<LegGap>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub marked_route: Option<MarkedSpan>,
    pub length_measure: LengthMeasure,
}

impl Leg {
    pub fn new(id: LegID, from: ControlID, to: ControlID) -> Self {
        Leg { id, from, to, shape: Vec::new(), gaps: Vec::new(), marked_route: None, length_measure: LengthMeasure::Straight }
    }

    pub fn measures_along_path(&self) -> bool {
        self.marked_route.is_some() || self.length_measure == LengthMeasure::AlongPath
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpecialSymbol {
    pub id: SpecialSymbolID,
    pub symbol: CourseSymbolID,
    pub points: Vec<MapPoint>,
    pub angle_degrees: f64,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub courses: Option<Vec<CourseID>>,
}
