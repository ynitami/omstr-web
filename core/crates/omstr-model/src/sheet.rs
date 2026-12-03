use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use crate::course_splits::SplitRangeReference;
use crate::event::{CourseID, Event};
use crate::primitives::{EntityID, MapPoint};
use crate::text::{is_whitespace_or_newline, lowercased};

pub enum SheetTag {}
pub enum SheetWindowTag {}

pub type SheetID = EntityID<SheetTag>;
pub type SheetWindowID = EntityID<SheetWindowTag>;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PaperPoint {
    pub x: f64,
    pub y: f64,
}

impl PaperPoint {
    pub const fn new(x: f64, y: f64) -> Self {
        PaperPoint { x, y }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PaperSize {
    A4,
    A3,
}

impl PaperSize {
    pub const ALL: [PaperSize; 2] = [PaperSize::A4, PaperSize::A3];

    pub fn portrait_millimetres(&self) -> (f64, f64) {
        match self {
            PaperSize::A4 => (210.0, 297.0),
            PaperSize::A3 => (297.0, 420.0),
        }
    }

    pub fn title(&self) -> &'static str {
        match self {
            PaperSize::A4 => "A4",
            PaperSize::A3 => "A3",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PaperOrientation {
    Portrait,
    Landscape,
}

impl PaperOrientation {
    pub fn title(&self) -> &'static str {
        match self {
            PaperOrientation::Portrait => "縦",
            PaperOrientation::Landscape => "横",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SheetPaper {
    pub size: PaperSize,
    pub orientation: PaperOrientation,
}

impl SheetPaper {
    pub const A4_LANDSCAPE: SheetPaper = SheetPaper { size: PaperSize::A4, orientation: PaperOrientation::Landscape };

    pub fn millimetres(&self) -> (f64, f64) {
        let (width, height) = self.size.portrait_millimetres();
        match self.orientation {
            PaperOrientation::Portrait => (width, height),
            PaperOrientation::Landscape => (height, width),
        }
    }

    pub fn title(&self) -> String {
        format!("{} {}", self.size.title(), self.orientation.title())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WindowShape {
    Circle,
    Rectangle,
}

impl WindowShape {
    pub fn title(&self) -> &'static str {
        match self {
            WindowShape::Circle => "円",
            WindowShape::Rectangle => "四角",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManualWindowFrame {
    pub map_center: MapPoint,
    pub width: f64,
    pub height: f64,
}

impl ManualWindowFrame {
    pub fn normalized(&self, shape: WindowShape) -> ManualWindowFrame {
        match shape {
            WindowShape::Circle => ManualWindowFrame { height: self.width, ..*self },
            WindowShape::Rectangle => *self,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetWindow {
    pub id: SheetWindowID,
    pub course: CourseID,
    pub shape: WindowShape,
    pub paper_center: PaperPoint,
    pub rotation_degrees: f64,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub manual_frame: Option<ManualWindowFrame>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub range: Option<SplitRangeReference>,
}

impl SheetWindow {
    pub fn new(id: SheetWindowID, course: CourseID, shape: WindowShape, paper_center: PaperPoint) -> Self {
        SheetWindow { id, course, shape, paper_center, rotation_degrees: 0.0, manual_frame: None, range: None }
    }

    pub fn normalized(&self) -> SheetWindow {
        SheetWindow {
            rotation_degrees: SheetAngle::normalized(self.rotation_degrees),
            manual_frame: self.manual_frame.map(|frame| frame.normalized(self.shape)),
            ..self.clone()
        }
    }
}

pub struct SheetAngle;

impl SheetAngle {
    pub fn normalized(degrees: f64) -> f64 {
        if !degrees.is_finite() {
            return 0.0;
        }
        let mut value = degrees % 360.0;
        if value < 0.0 {
            value += 360.0;
        }
        if value >= 360.0 {
            value -= 360.0;
        }
        if value == 0.0 {
            0.0
        } else {
            value
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintSheet {
    pub id: SheetID,
    pub name: String,
    pub paper: SheetPaper,
    pub draws_title: bool,
    pub draws_cut_lines: bool,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub title_position: Option<PaperPoint>,
    pub windows: Vec<SheetWindow>,
}

impl PrintSheet {
    pub fn new(id: SheetID, name: impl Into<String>) -> Self {
        PrintSheet {
            id,
            name: name.into(),
            paper: SheetPaper::A4_LANDSCAPE,
            draws_title: true,
            draws_cut_lines: false,
            title_position: None,
            windows: Vec::new(),
        }
    }

    pub fn window(&self, id: &SheetWindowID) -> Option<&SheetWindow> {
        self.windows.iter().find(|window| &window.id == id)
    }

    pub fn window_number(&self, id: &SheetWindowID) -> Option<usize> {
        self.windows.iter().position(|window| &window.id == id).map(|index| index + 1)
    }
}

pub struct SheetName;

impl SheetName {
    pub fn file_name(name: &str) -> String {
        name.replace('/', "-").replace(':', "-")
    }

    pub fn collision_key(name: &str) -> String {
        let composed: String = SheetName::file_name(name).nfc().collect();
        lowercased(&composed)
    }

    pub fn default_name(number: usize) -> String {
        format!("シート {number}")
    }

    pub fn first_free_default_name(names: &[String]) -> String {
        let taken = SheetName::collision_keys(names);
        let mut number = 1;
        while taken.contains(&SheetName::collision_key(&SheetName::default_name(number))) {
            number += 1;
        }
        SheetName::default_name(number)
    }

    pub fn distinct(name: &str, names: &[String]) -> String {
        let taken = SheetName::collision_keys(names);
        if !taken.contains(&SheetName::collision_key(name)) {
            return name.to_string();
        }
        let mut number = 2;
        while taken.contains(&SheetName::collision_key(&format!("{name}（{number}）"))) {
            number += 1;
        }
        format!("{name}（{number}）")
    }

    fn collision_keys(names: &[String]) -> HashSet<String> {
        names.iter().map(|name| SheetName::collision_key(name)).collect()
    }
}

impl Event {
    pub fn sheet(&self, id: &SheetID) -> Option<&PrintSheet> {
        self.sheets.iter().find(|sheet| &sheet.id == id)
    }

    pub fn normalize_sheets(&mut self) {
        let known: HashSet<CourseID> = self.courses.iter().map(|course| course.id.clone()).collect();
        let original_names: Vec<String> = self.sheets.iter().map(|sheet| sheet.name.clone()).collect();
        let mut names: Vec<String> = Vec::new();
        for sheet in &mut self.sheets {
            sheet.windows = sheet.windows.iter().filter(|window| known.contains(&window.course)).map(SheetWindow::normalized).collect();
            sheet.name = if sheet.name.trim_matches(is_whitespace_or_newline).is_empty() {
                let among: Vec<String> = names.iter().chain(original_names.iter()).cloned().collect();
                SheetName::first_free_default_name(&among)
            } else {
                SheetName::distinct(&sheet.name, &names)
            };
            names.push(sheet.name.clone());
        }
    }
}
