use omstr_model::event::CourseID;
use omstr_model::sheet::{PaperPoint, SheetWindowID, WindowShape};
use omstr_model::primitives::MapPoint;
use omstr_model::sheet_layout::{SheetGeometry, SheetSize, WindowOutline, WindowSizing};
use omstr_model::sheet_title::SheetTitle;
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_path::Point;

use super::pages::{PageRequest, SidebarPage};
use super::DocumentState;
use crate::map_press::DRAG_THRESHOLD_POINTS;
use crate::north_line_rules::set_omits_north_lines;
use crate::press_rules::Stage;
use crate::sheet_editing::{self, layout_in, SheetContext};
use crate::sheet_paper_press::{paper_target, DialSize, PaperPressTarget, SheetDial};
use crate::tool::Tool;

pub const DIAL_RADIUS_POINTS: f64 = 10.0;
pub const DIAL_HIT_POINTS: f64 = 14.0;
pub const EDGE_HIT_POINTS: f64 = 6.0;

#[derive(Clone, Debug, PartialEq)]
pub enum PaperGesture {
    Pan,
    MoveWindow { window: SheetWindowID, grab: Point },
    Rotate(SheetWindowID),
    Resize { window: SheetWindowID, horizontal: bool },
    MoveTitle { grab: Point },
}

#[derive(Clone, Debug, PartialEq)]
pub struct PaperPress {
    pub gesture: PaperGesture,
    pub adds_window_on_click: Option<PaperPoint>,
    pub page: Option<PageRequest>,
}

impl PaperPress {
    fn of(gesture: PaperGesture) -> PaperPress {
        PaperPress { gesture, adds_window_on_click: None, page: None }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaperMenuCommand {
    DeleteWindow(SheetWindowID),
    NorthUp(SheetWindowID),
    Sizing(WindowSizing, SheetWindowID),
    OmitsNorthLines(bool, CourseID),
}

#[derive(Clone, Debug, PartialEq)]
pub struct PaperMenuItem {
    pub title: String,
    pub command: PaperMenuCommand,
    pub is_enabled: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaperPressing {
    Pressed { press: PaperPress, start: PaperPoint, points_per_mm: f64 },
    Dragging(PaperGesture),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaperMove {
    Waiting,
    Pans,
    Edits,
}

fn dial(points_per_mm: f64) -> DialSize {
    DialSize { radius: DIAL_RADIUS_POINTS / points_per_mm, reach: DIAL_HIT_POINTS / points_per_mm }
}

fn catalog() -> &'static CourseSymbolCatalog {
    CourseSymbolCatalog::isom2017_2()
}

impl DocumentState {
    pub fn dial_center(&self, window: &SheetWindowID, points_per_mm: f64) -> Option<Point> {
        let sheet = self.open_sheet()?;
        let layout = layout_in(&self.event, window, &sheet.id, catalog()).ok()?;
        Some(SheetDial::center(&layout, sheet.draws_cut_lines, DIAL_RADIUS_POINTS / points_per_mm))
    }

    pub fn edge_grab(&self, point: PaperPoint, points_per_mm: f64) -> Option<(SheetWindowID, bool)> {
        let window = self.selected_sheet_window()?;
        window.manual_frame?;
        let sheet = self.open_sheet_id.as_ref()?;
        let layout = layout_in(&self.event, &window.id, sheet, catalog()).ok()?;
        let tolerance = EDGE_HIT_POINTS / points_per_mm;
        let center = layout.paper_center();
        match layout.outline() {
            WindowOutline::Circle { radius, .. } => {
                ((point.x - center.x).hypot(point.y - center.y) - radius).abs().le(&tolerance).then(|| (window.id.clone(), true))
            }
            WindowOutline::Rectangle(rect) => {
                let near_vertical = ((point.x - rect.min_x()).abs() <= tolerance || (point.x - rect.max_x()).abs() <= tolerance)
                    && point.y >= rect.min_y() - tolerance
                    && point.y <= rect.max_y() + tolerance;
                let near_horizontal = ((point.y - rect.min_y()).abs() <= tolerance || (point.y - rect.max_y()).abs() <= tolerance)
                    && point.x >= rect.min_x() - tolerance
                    && point.x <= rect.max_x() + tolerance;
                if near_vertical {
                    Some((window.id.clone(), true))
                } else if near_horizontal {
                    Some((window.id.clone(), false))
                } else {
                    None
                }
            }
        }
    }

    pub fn begin_paper_press(&mut self, point: PaperPoint, points_per_mm: f64, page: SidebarPage, context: &SheetContext) -> Option<PaperPress> {
        let sheet = self.open_sheet()?.clone();
        if let Some((window, horizontal)) = self.edge_grab(point, points_per_mm) {
            return Some(PaperPress::of(PaperGesture::Resize { window, horizontal }));
        }
        let target = paper_target(&self.event, point, &sheet.id, self.selected_window.as_ref(), dial(points_per_mm), context);
        Some(match target {
            PaperPressTarget::NorthDial(id) => PaperPress::of(PaperGesture::Rotate(id)),
            PaperPressTarget::Title => {
                self.selected_window = None;
                self.selects_title = true;
                let bounds = SheetTitle::layout(&self.event, &sheet, context.library, context.measures).bounds;
                PaperPress::of(PaperGesture::MoveTitle { grab: Point::new(point.x - bounds.min_x(), point.y - bounds.min_y()) })
            }
            PaperPressTarget::Window(id) => {
                let request = self.select_window(Some(&id), Some(&sheet.id), page);
                let center = sheet.window(&id).map(|window| window.paper_center).unwrap_or(point);
                PaperPress { gesture: PaperGesture::MoveWindow { window: id, grab: Point::new(point.x - center.x, point.y - center.y) }, adds_window_on_click: None, page: request }
            }
            PaperPressTarget::Paper => {
                self.selects_title = false;
                if self.tool == Tool::Window {
                    return Some(PaperPress { gesture: PaperGesture::Pan, adds_window_on_click: Some(point), page: None });
                }
                self.select_window(None, None, page);
                PaperPress::of(PaperGesture::Pan)
            }
        })
    }

    pub fn start_paper_drag(&mut self, press: &PaperPress) -> PaperGesture {
        if press.gesture != PaperGesture::Pan {
            self.begin_preview();
        }
        press.gesture.clone()
    }

    pub fn paper_dragged(&mut self, gesture: &PaperGesture, point: PaperPoint, constrained: bool) {
        let Some(sheet) = self.open_sheet().cloned() else { return };
        let mut edited = self.event.clone();
        match gesture {
            PaperGesture::Pan => return,
            PaperGesture::MoveWindow { window, grab } => {
                let _ = sheet_editing::move_window(&mut edited, window, &sheet.id, PaperPoint::new(point.x - grab.x, point.y - grab.y));
            }
            PaperGesture::Rotate(window) => {
                let Some(center) = sheet.window(window).map(|found| found.paper_center) else { return };
                let degrees = SheetDial::degrees(Point::new(center.x, center.y), Point::new(point.x, point.y), if constrained { 15.0 } else { 1.0 });
                let _ = sheet_editing::rotate_window(&mut edited, window, &sheet.id, degrees);
            }
            PaperGesture::Resize { window, horizontal } => {
                let Some(found) = sheet.window(window) else { return };
                let Some(frame) = found.manual_frame else { return };
                let center = found.paper_center;
                let size = match found.shape {
                    WindowShape::Circle => {
                        let diameter = (point.x - center.x).hypot(point.y - center.y) * 2.0;
                        SheetSize::new(diameter, diameter)
                    }
                    WindowShape::Rectangle => {
                        let dx = (point.x - center.x).abs() * 2.0;
                        let dy = (point.y - center.y).abs() * 2.0;
                        SheetSize::new(if *horizontal { dx } else { frame.width }, if *horizontal { frame.height } else { dy })
                    }
                };
                let _ = sheet_editing::resize_window_in(&mut edited, window, &sheet.id, size, catalog());
            }
            PaperGesture::MoveTitle { grab } => {
                let _ = sheet_editing::move_title(&mut edited, &sheet.id, PaperPoint::new(point.x - grab.x, point.y - grab.y));
            }
        }
        self.preview(edited);
    }

    pub fn paper_released(&mut self, gesture: &PaperGesture) {
        match gesture {
            PaperGesture::Pan => {}
            PaperGesture::MoveWindow { .. } => self.commit_preview("窓を動かす"),
            PaperGesture::Rotate(_) => self.commit_preview("窓を回す"),
            PaperGesture::Resize { .. } => self.commit_preview("窓の大きさを変える"),
            PaperGesture::MoveTitle { .. } => self.commit_preview("見出しを動かす"),
        }
    }

    pub fn paper_clicked(&mut self, press: &PaperPress, page: SidebarPage, context: &SheetContext) -> Option<PageRequest> {
        let position = press.adds_window_on_click?;
        let sheet = self.open_sheet_id.clone()?;
        self.add_window(&sheet, Some(position), page, context).1
    }

    pub fn nudge_selected_window(&mut self, dx: f64, dy: f64) -> bool {
        if !self.is_paper() {
            return false;
        }
        let (Some(sheet), Some(window)) = (self.open_sheet_id.clone(), self.selected_sheet_window().cloned()) else { return false };
        self.move_window(&window.id, &sheet, PaperPoint::new(window.paper_center.x + dx, window.paper_center.y + dy));
        true
    }

    pub fn delete_selected_window(&mut self) -> bool {
        if !self.is_paper() {
            return false;
        }
        let (Some(sheet), Some(window)) = (self.open_sheet_id.clone(), self.selected_window.clone()) else { return false };
        self.delete_window(&window, &sheet);
        true
    }

    pub fn escape_on_paper(&mut self, page: SidebarPage) -> bool {
        if self.stage != Stage::Output || !(self.is_on_sheet_page(page) || self.is_paper()) {
            return false;
        }
        if self.selected_window.is_some() || self.selects_title {
            self.selected_window = None;
            self.selects_title = false;
            return true;
        }
        if !self.is_paper() || self.tool == Tool::Select {
            return false;
        }
        self.set_tool(Tool::Select);
        true
    }

    pub fn escape_from_canvas(&mut self, page: SidebarPage) {
        if self.escape_on_paper(page) {
            return;
        }
        self.cancel_on_escape();
    }

    pub fn paper_menu(&mut self, point: PaperPoint, points_per_mm: f64, page: SidebarPage, context: &SheetContext) -> Option<Vec<PaperMenuItem>> {
        let sheet = self.open_sheet()?.clone();
        let id = match paper_target(&self.event, point, &sheet.id, self.selected_window.as_ref(), dial(points_per_mm), context) {
            PaperPressTarget::Window(found) | PaperPressTarget::NorthDial(found) => found,
            PaperPressTarget::Title | PaperPressTarget::Paper => return None,
        };
        let window = sheet.window(&id)?.clone();
        self.select_window(Some(&id), Some(&sheet.id), page);
        let manual = window.manual_frame.is_some();
        let mut items = vec![
            PaperMenuItem { title: "窓を消す".to_string(), command: PaperMenuCommand::DeleteWindow(id.clone()), is_enabled: true },
            PaperMenuItem { title: "北を上に".to_string(), command: PaperMenuCommand::NorthUp(id.clone()), is_enabled: window.rotation_degrees != 0.0 },
            PaperMenuItem {
                title: if manual { "記号に合わせる" } else { "手で決める" }.to_string(),
                command: PaperMenuCommand::Sizing(if manual { WindowSizing::Fitted } else { WindowSizing::Manual }, id),
                is_enabled: true,
            },
        ];
        items.extend(self.north_line_menu_items(&window.course));
        Some(items)
    }

    pub fn north_line_menu_items(&self, course: &CourseID) -> Vec<PaperMenuItem> {
        let Some(found) = self.event.course(course) else { return Vec::new() };
        let omits = !found.omits_north_lines;
        let title = if omits { "このコースの磁北線を描かない" } else { "このコースの磁北線を描く" };
        vec![PaperMenuItem { title: title.to_string(), command: PaperMenuCommand::OmitsNorthLines(omits, course.clone()), is_enabled: true }]
    }

    pub fn run_paper_menu(&mut self, command: &PaperMenuCommand, context: &SheetContext) {
        let Some(sheet) = self.open_sheet_id.clone() else { return };
        match command {
            PaperMenuCommand::DeleteWindow(id) => self.delete_window(id, &sheet),
            PaperMenuCommand::NorthUp(id) => self.rotate_window(id, &sheet, 0.0),
            PaperMenuCommand::Sizing(sizing, id) => self.set_window_sizing(*sizing, id, &sheet, context),
            PaperMenuCommand::OmitsNorthLines(omits, course) => self.set_omits_north_lines(*omits, course),
        }
    }

    pub fn set_omits_north_lines(&mut self, omits: bool, course: &CourseID) {
        let name = if omits { "磁北線を描かない" } else { "磁北線を描く" };
        self.perform(name, |event, _| set_omits_north_lines(event, omits, course));
    }

    pub fn paper_point_of(&self, pdf: MapPoint) -> Option<PaperPoint> {
        let sheet = self.open_sheet()?;
        let height = SheetGeometry::new(sheet.paper).paper_size.height;
        Some(PaperPoint::new(pdf.x, height - pdf.y))
    }

    pub fn paper_pressing(&self) -> Option<&PaperPressing> {
        self.paper_pressing.as_ref()
    }

    pub fn paper_press_down(&mut self, pdf: MapPoint, points_per_mm: f64, page: SidebarPage, context: &SheetContext) {
        self.paper_pressing = None;
        let Some(start) = self.paper_point_of(pdf) else { return };
        let press = self.begin_paper_press(start, points_per_mm, page, context);
        self.paper_pressing = press.map(|press| PaperPressing::Pressed { press, start, points_per_mm });
    }

    pub fn paper_press_moved(&mut self, pdf: MapPoint, constrained: bool) -> PaperMove {
        let Some(point) = self.paper_point_of(pdf) else { return PaperMove::Waiting };
        let gesture = match self.paper_pressing.clone() {
            None => return PaperMove::Waiting,
            Some(PaperPressing::Dragging(gesture)) => gesture,
            Some(PaperPressing::Pressed { press, start, points_per_mm }) => {
                if (point.x - start.x).hypot(point.y - start.y) < DRAG_THRESHOLD_POINTS / points_per_mm {
                    return PaperMove::Waiting;
                }
                let gesture = self.start_paper_drag(&press);
                self.paper_pressing = Some(PaperPressing::Dragging(gesture.clone()));
                gesture
            }
        };
        if gesture == PaperGesture::Pan {
            return PaperMove::Pans;
        }
        self.paper_dragged(&gesture, point, constrained);
        PaperMove::Edits
    }

    pub fn paper_press_up(&mut self, page: SidebarPage, context: &SheetContext) -> Option<PageRequest> {
        match self.paper_pressing.take()? {
            PaperPressing::Dragging(gesture) => {
                self.paper_released(&gesture);
                None
            }
            PaperPressing::Pressed { press, .. } => self.paper_clicked(&press, page, context),
        }
    }
}
