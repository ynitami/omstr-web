#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use omstr_edit::event_editing::{add_control, add_course, insert_into};
use omstr_edit::leg_editing::{add_bend, move_bend};
use omstr_edit::fork_editing::{insert_at, insert_fork, ElementContainer, ElementLocation};
use omstr_edit::picking::{CourseDisplay, CourseView};
use omstr_model::event::{ControlID, ControlKind, CourseControlID, CourseID, Event};
use omstr_model::primitives::MapPoint;
use omstr_path::Point;

static NEXT: AtomicU64 = AtomicU64::new(1);

pub fn ids() -> [u8; 16] {
    let mut bytes = [0u8; 16];
    bytes[8..].copy_from_slice(&NEXT.fetch_add(1, Ordering::Relaxed).to_be_bytes());
    bytes
}

pub fn point(x: f64, y: f64) -> MapPoint {
    MapPoint::new(x, y)
}

pub struct LegCourseFixture {
    pub event: Event,
    pub course_id: CourseID,
    pub start: ControlID,
    pub one: ControlID,
    pub two: ControlID,
    pub finish: ControlID,
    pub placed: HashMap<ControlID, CourseControlID>,
}

impl LegCourseFixture {
    pub const MAP_PER_POINT: f64 = 25.4 / 72.0;
    pub const TOLERANCE: f64 = 4.0 * LegCourseFixture::MAP_PER_POINT;

    pub fn new() -> LegCourseFixture {
        let mut event = Event::new("E", 10000);
        let course_id = add_course(&mut event, "A", 10000, &mut ids);
        let start = add_control(&mut event, ControlKind::Start, point(0.0, 0.0), None, &mut ids);
        let one = add_control(&mut event, ControlKind::Control, point(100.0, 0.0), None, &mut ids);
        let two = add_control(&mut event, ControlKind::Control, point(200.0, 0.0), None, &mut ids);
        let finish = add_control(&mut event, ControlKind::Finish, point(300.0, 0.0), None, &mut ids);
        let mut placed = HashMap::new();
        for control in [&start, &one, &two, &finish] {
            placed.insert(control.clone(), insert_into(&mut event, control, &course_id, None, &mut ids).unwrap());
        }
        LegCourseFixture { event, course_id, start, one, two, finish, placed }
    }

    pub fn view(&self) -> CourseView<'_> {
        CourseView::new(&self.event, Some(&self.course_id))
    }

    pub fn placed(&self, control: &ControlID) -> CourseControlID {
        self.placed[control].clone()
    }

    pub fn circles(&self, zoom: f64) -> Vec<omstr_edit::leg_trace::ControlCircle> {
        self.view().control_circles(LegCourseFixture::TOLERANCE / zoom).into_iter().map(|shown| shown.circle).collect()
    }

    pub fn pluses(&self, a: &ControlID, b: &ControlID, zoom: f64) -> Vec<omstr_edit::leg_plus::LegPlus> {
        omstr_edit::leg_plus::leg_pluses(&self.event, a, b, &self.course_id, LegCourseFixture::MAP_PER_POINT / zoom, &self.circles(zoom))
    }

    pub fn bend(&mut self, a: &ControlID, b: &ControlID, points: &[MapPoint]) {
        for target in points {
            let path = self.event.leg_path(a, b, &self.course_id).unwrap();
            let along = path.nearest(Point::new(target.x, 0.0)).distance_along;
            let index = add_bend(&mut self.event, a, b, &self.course_id, path.point_at_distance(along).into(), &mut ids).unwrap();
            move_bend(&mut self.event, a, b, &self.course_id, index, *target, &mut ids).unwrap();
        }
    }
}

pub fn farthest(path: &omstr_path::SegmentedPath, other: &omstr_path::SegmentedPath) -> f64 {
    let samples = 60;
    let total = path.length();
    (0..=samples).map(|k| other.nearest(path.point_at_distance(total * f64::from(k) / f64::from(samples))).distance).fold(0.0, f64::max)
}

pub struct Forked {
    pub event: Event,
    pub course_id: CourseID,
    pub up: ControlID,
    pub down: ControlID,
}

impl Forked {
    pub fn new() -> Forked {
        let mut event = Event::new("E", 10000);
        let course_id = add_course(&mut event, "A", 10000, &mut ids);
        let start = add_control(&mut event, ControlKind::Start, point(0.0, 0.0), None, &mut ids);
        let up = add_control(&mut event, ControlKind::Control, point(100.0, 50.0), None, &mut ids);
        let down = add_control(&mut event, ControlKind::Control, point(100.0, -50.0), None, &mut ids);
        let finish = add_control(&mut event, ControlKind::Finish, point(200.0, 0.0), None, &mut ids);
        insert_into(&mut event, &start, &course_id, None, &mut ids).unwrap();
        insert_into(&mut event, &finish, &course_id, None, &mut ids).unwrap();
        let fork = insert_fork(&mut event, &ElementLocation::new(ElementContainer::Course(course_id.clone()), 1), 2, &mut ids).unwrap();
        let branches: Vec<_> = event.fork(&fork).unwrap().branches.iter().map(|branch| branch.id.clone()).collect();
        insert_at(&mut event, &up, &ElementLocation::new(ElementContainer::Branch(branches[0].clone()), 0), &mut ids).unwrap();
        insert_at(&mut event, &down, &ElementLocation::new(ElementContainer::Branch(branches[1].clone()), 0), &mut ids).unwrap();
        Forked { event, course_id, up, down }
    }

    pub fn view(&self, display: CourseDisplay) -> CourseView<'_> {
        CourseView::with(&self.event, Some(&self.course_id), display, None, true)
    }
}

pub fn print_area() -> omstr_model::primitives::MapRect {
    omstr_model::primitives::MapRect::new(-10.0, -40.0, 110.0, 20.0)
}

pub fn two_courses() -> Event {
    let mut event = Event::new("Two", 10000);
    let mut random_bytes = ids;
    let course = add_course(&mut event, "A", 10000, &mut random_bytes);
    for (kind, x, y) in [(ControlKind::Start, 0.0, 0.0), (ControlKind::Control, 40.0, -10.0), (ControlKind::Control, 80.0, 0.0), (ControlKind::Finish, 100.0, -30.0)] {
        let control = add_control(&mut event, kind, point(x, y), None, &mut random_bytes);
        insert_into(&mut event, &control, &course, None, &mut random_bytes).unwrap();
    }
    event.courses[0].print_area = Some(print_area());
    let mut second = event.courses[0].clone();
    second.id = CourseID::new("course-b");
    second.name = "B".to_string();
    second.print_area = None;
    event.courses.push(second);
    event
}

pub fn state(event: Event) -> omstr_edit::document_state::DocumentState {
    omstr_edit::document_state::DocumentState::new(event, Box::new(ids))
}

pub const HARNESS_TOLERANCE: f64 = 4.0 / 6.0;

pub struct App {
    pub model: omstr_edit::document_state::DocumentState,
}

impl App {
    pub fn new() -> App {
        let mut model = state(Event::new("新しい大会", 10000));
        model.add_course();
        App { model }
    }

    pub fn with(event: Event) -> App {
        App { model: state(event) }
    }

    pub fn input(&self, at: MapPoint) -> omstr_edit::map_press::PressInput {
        omstr_edit::map_press::PressInput::new(at, HARNESS_TOLERANCE)
    }

    pub fn click_at(&mut self, at: MapPoint) -> omstr_edit::later_stage::Outcome {
        self.click_with(self.input(at))
    }

    pub fn click(&mut self, x: f64, y: f64) -> omstr_edit::later_stage::Outcome {
        self.click_at(point(x, y))
    }

    pub fn click_with(&mut self, input: omstr_edit::map_press::PressInput) -> omstr_edit::later_stage::Outcome {
        self.model.press_down(&input);
        self.model.press_up()
    }

    pub fn drag(&mut self, from: MapPoint, to: MapPoint) -> omstr_edit::later_stage::Outcome {
        self.drag_with(self.input(from), to)
    }

    pub fn drag_with(&mut self, input: omstr_edit::map_press::PressInput, to: MapPoint) -> omstr_edit::later_stage::Outcome {
        let from = input.point;
        self.model.press_down(&input);
        for step in 1..=6 {
            let t = step as f64 / 6.0;
            self.model.press_moved(point(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t));
        }
        self.model.press_up()
    }

    pub fn drag_through(&mut self, points: &[MapPoint], release: bool) -> Option<omstr_edit::later_stage::Outcome> {
        self.model.press_down(&self.input(points[0]));
        for at in &points[1..] {
            self.model.press_moved(*at);
        }
        release.then(|| self.model.press_up())
    }

    pub fn pluses(&self) -> Vec<omstr_edit::leg_plus::LegPlus> {
        self.model.leg_pluses(omstr_edit::map_press::map_per_point(HARNESS_TOLERANCE))
    }

    pub fn course(&self) -> omstr_model::event::Course {
        self.model.course().unwrap().clone()
    }

    pub fn controls(&self) -> Vec<omstr_model::event::Control> {
        let course = self.course();
        course.course_controls().iter().filter_map(|placed| self.model.event().control(&placed.control_id).cloned()).collect()
    }

    pub fn codes(&self) -> Vec<String> {
        self.controls().into_iter().map(|control| control.code).collect()
    }

    pub fn build_course(&mut self) {
        use omstr_edit::tool::Tool;
        self.model.set_tool(Tool::Add(ControlKind::Start));
        self.click(10.0, -10.0);
        self.model.set_tool(Tool::Add(ControlKind::Control));
        self.click(40.0, -20.0);
        self.click(70.0, -15.0);
        self.model.set_tool(Tool::Add(ControlKind::Finish));
        self.click(90.0, -60.0);
    }
}

pub fn with_sheet_context<T>(body: impl FnOnce(&omstr_edit::sheet_editing::SheetContext) -> T) -> T {
    let library = omstr_text::FontLibrary::latin_only();
    let measures = omstr_model::sheet_title::TitleMeasures::BUNDLED;
    body(&omstr_edit::sheet_editing::SheetContext { library: &library, measures: &measures, catalog: omstr_model::symbology::CourseSymbolCatalog::isom2017_2() })
}

pub fn with_window(app: &mut App, shape: omstr_model::sheet::WindowShape) -> (omstr_model::sheet::SheetID, omstr_model::sheet::SheetWindowID) {
    use omstr_edit::document_state::pages::SidebarPage;
    use omstr_model::sheet_layout::{SheetSize, WindowSizing};
    app.model.add_sheet();
    let sheet = app.model.event().sheets.last().unwrap().id.clone();
    let window = with_sheet_context(|context| {
        let (window, _) = app.model.add_window(&sheet, Some(omstr_model::sheet::PaperPoint::new(100.0, 110.0)), SidebarPage::Sheets, context);
        let window = window.unwrap();
        app.model.set_window_shape(shape, &window, &sheet, context);
        app.model.set_window_sizing(WindowSizing::Manual, &window, &sheet, context);
        let size = window_size(app, &sheet, &window);
        app.model.resize_window(&window, &sheet, SheetSize::new(size.width + 40.0, size.height + 40.0), context);
        window
    });
    (sheet, window)
}

pub fn window_layout(app: &App, sheet: &omstr_model::sheet::SheetID, window: &omstr_model::sheet::SheetWindowID) -> omstr_model::sheet_layout::SheetWindowLayout<'static> {
    omstr_edit::sheet_editing::layout_in(app.model.event(), window, sheet, omstr_model::symbology::CourseSymbolCatalog::isom2017_2()).unwrap()
}

pub fn window_size(app: &App, sheet: &omstr_model::sheet::SheetID, window: &omstr_model::sheet::SheetWindowID) -> omstr_model::sheet_layout::SheetSize {
    window_layout(app, sheet, window).size
}

pub fn map_center(app: &App, sheet: &omstr_model::sheet::SheetID, window: &omstr_model::sheet::SheetWindowID) -> MapPoint {
    window_layout(app, sheet, window).map_center
}
