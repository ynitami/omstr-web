use omstr_model::primitives::MapPoint;
use omstr_model::sheet::{SheetID, SheetWindowID};
use omstr_model::sheet_layout::SheetWindowLayout;
use omstr_path::{AffineTransform, Path};

use super::sheet_rows::degrees_text;
use super::DocumentState;
use crate::map_press::{reaches, PressInput};
use crate::picking::Selection;
use crate::press_rules::{PressGesture, PressTarget, Stage};

#[derive(Clone, Debug, PartialEq)]
pub struct ShownMapWindow {
    pub sheet: SheetID,
    pub window: SheetWindowID,
    pub number: usize,
    pub layout: SheetWindowLayout<'static>,
    pub path: Path,
    pub selected: bool,
    pub label: String,
    pub top_left: MapPoint,
}

impl ShownMapWindow {
    pub fn is_manual(&self) -> bool {
        self.layout.window.manual_frame.is_some()
    }
}

pub fn map_from_paper(layout: &SheetWindowLayout) -> AffineTransform {
    let t = &layout.paper_from_map;
    let determinant = t.a * t.d - t.b * t.c;
    let a = t.d / determinant;
    let b = -t.b / determinant;
    let c = -t.c / determinant;
    let d = t.a / determinant;
    let tx = -(a * t.tx + c * t.ty);
    let ty = -(b * t.tx + d * t.ty);
    let height = layout.paper_size.height;
    AffineTransform { a, b, c: -c, d: -d, tx: c * height + tx, ty: d * height + ty }
}

impl DocumentState {
    pub fn shown_map_windows(&self) -> Vec<ShownMapWindow> {
        self.map_window_marks()
            .into_iter()
            .map(|mark| {
                let path = mark.layout.outline().path().transformed(&map_from_paper(&mark.layout));
                let bounds = path.bounding_box();
                let sheet_name = self.event.sheet(&mark.sheet).map(|sheet| sheet.name.clone()).unwrap_or_default();
                let range = mark.layout.range.as_ref().map(|range| format!("・分割範囲 {}", range.number)).unwrap_or_default();
                let sizing = if mark.layout.window.manual_frame.is_none() { "記号に合わせる" } else { "手で決める" };
                let label = format!("{sheet_name}・窓 {}{range}・{}・{sizing}", mark.layout.number, degrees_text(mark.layout.window.rotation_degrees));
                let top_left = bounds.map_or(mark.layout.map_center, |bounds| MapPoint::new(bounds.min_x(), bounds.max_y()));
                ShownMapWindow {
                    sheet: mark.sheet,
                    window: mark.layout.window.id.clone(),
                    number: mark.layout.number,
                    path,
                    selected: mark.selected,
                    label,
                    top_left,
                    layout: mark.layout,
                }
            })
            .collect()
    }

    pub fn shows_split_tags(&self) -> bool {
        self.stage == Stage::Course && self.course().is_some_and(|course| course.has_splits()) && !self.view().shows_overview
    }

    pub fn hover_target(&mut self, input: &PressInput) -> Option<Selection> {
        let pending = self.begin_press_quietly(input, true);
        self.hover_plus = if pending.target == PressTarget::LegPlus { pending.plus } else { None };
        let action = self.press(&pending, PressGesture::Click).action();
        if reaches(&action) {
            pending.picked
        } else {
            None
        }
    }

    pub fn leave_hover(&mut self) {
        self.hover_plus = None;
    }
}
