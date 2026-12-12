#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

use std::path::PathBuf;

use omstr_edit::document_state::{DocumentState, RandomBytes};
use omstr_edit::map_press::{PendingPress, PressInput};
use omstr_edit::picking::Selection;
use omstr_edit::press_rules::Stage;
use omstr_edit::sheet_editing::{add_sheet, add_window, rename_sheet, NewWindow, SheetContext};
use omstr_edit::tool::Tool;
use omstr_export::canvas_hits::{canvas_press_input, hover_target, later_stage_hits, CanvasHitSources};
use omstr_export::canvas_scene::custom_painting;
use omstr_export::canvas_tags::{map_window_tags, split_tags, BundledTagFont, MapWindowTag, SplitCanvasTag};
use omstr_model::event::{Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::sheet::{PaperPoint, SheetID};
use omstr_model::sheet_title::TitleMeasures;
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_text::FontLibrary;

pub fn fonts_folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fonts")
}

pub fn japanese_fonts() -> FontLibrary {
    let read = |name: &str| std::fs::read(fonts_folder().join(name)).expect("the bundled Japanese font is in fonts/");
    FontLibrary::with_japanese(read("BIZUDGothic-Regular.ttf"), read("BIZUDGothic-Bold.ttf")).expect("the bundled Japanese fonts load")
}

pub fn counting_ids() -> RandomBytes {
    let mut next = 0u128;
    Box::new(move || {
        next += 1;
        next.to_be_bytes()
    })
}

pub fn point(x: f64, y: f64) -> MapPoint {
    MapPoint::new(x, y)
}

pub struct Canvas {
    pub model: DocumentState,
    pub fonts: FontLibrary,
    pub points_per_mm: f64,
    pub description_table: Option<MapRect>,
}

impl Canvas {
    pub fn new(event: Event, points_per_mm: f64) -> Canvas {
        Canvas { model: DocumentState::new(event, counting_ids()), fonts: japanese_fonts(), points_per_mm, description_table: None }
    }

    pub fn tolerance(&self) -> f64 {
        4.0 / self.points_per_mm
    }

    pub fn input(&self, at: MapPoint) -> PressInput {
        let custom = custom_painting(&self.model, &self.fonts);
        let measure = BundledTagFont(&self.fonts);
        let sources = CanvasHitSources { measure: &measure, custom: &custom, description_table: self.description_table };
        canvas_press_input(&self.model, &sources, at, self.tolerance()).expect("the tag text has glyphs")
    }

    pub fn empty_input(&self, at: MapPoint) -> PressInput {
        PressInput::new(at, self.tolerance())
    }

    pub fn hits(&self, at: MapPoint) -> omstr_edit::map_press::CanvasHits {
        let custom = custom_painting(&self.model, &self.fonts);
        let measure = BundledTagFont(&self.fonts);
        let sources = CanvasHitSources { measure: &measure, custom: &custom, description_table: self.description_table };
        later_stage_hits(&self.model, &sources, at, self.tolerance()).expect("the tag text has glyphs")
    }

    pub fn begin_press(&mut self, at: MapPoint) -> PendingPress {
        let input = self.input(at);
        self.model.begin_press(&input)
    }

    pub fn click(&mut self, x: f64, y: f64) {
        let input = self.input(point(x, y));
        self.model.press_down(&input);
        self.model.press_up();
    }

    pub fn hover(&mut self, x: f64, y: f64) -> Option<Selection> {
        let tolerance = self.tolerance();
        let custom = custom_painting(&self.model, &self.fonts);
        let measure = BundledTagFont(&self.fonts);
        let sources = CanvasHitSources { measure: &measure, custom: &custom, description_table: self.description_table };
        hover_target(&mut self.model, &sources, point(x, y), tolerance).expect("the tag text has glyphs")
    }

    pub fn window_tags(&self, points_per_mm: f64) -> Vec<MapWindowTag> {
        map_window_tags(&self.model, &BundledTagFont(&self.fonts), points_per_mm).expect("the tag text has glyphs")
    }

    pub fn split_tags(&self, points_per_mm: f64) -> Vec<SplitCanvasTag> {
        split_tags(&self.model, &BundledTagFont(&self.fonts), points_per_mm).expect("the tag text has glyphs")
    }

    pub fn build_course(&mut self) {
        self.model.add_course();
        self.model.set_tool(Tool::Add(ControlKind::Start));
        self.click(10.0, -10.0);
        self.model.set_tool(Tool::Add(ControlKind::Control));
        self.click(40.0, -20.0);
        self.click(70.0, -15.0);
        self.model.set_tool(Tool::Add(ControlKind::Finish));
        self.click(90.0, -60.0);
        assert_eq!(self.model.course().expect("a course").course_controls().len(), 4);
    }

    pub fn course_control(&self, index: usize) -> CourseControlID {
        self.model.course().expect("a course").course_controls()[index].id.clone()
    }
}

pub fn with_sheet_context<T>(body: impl FnOnce(&SheetContext) -> T) -> T {
    let library = japanese_fonts();
    let measures = TitleMeasures::BUNDLED;
    body(&SheetContext { library: &library, measures: &measures, catalog: CourseSymbolCatalog::isom2017_2() })
}

pub const MAP_WINDOW_SPOTS: [(&str, ControlKind, f64, f64); 4] =
    [("s", ControlKind::Start, 10.0, -12.0), ("41", ControlKind::Control, 31.0, -9.0), ("42", ControlKind::Control, 47.0, -26.0), ("f", ControlKind::Finish, 6.0, -55.0)];

pub fn map_window_event(windows_of_a: usize) -> (Event, SheetID) {
    let mut event = Event::new("Map", 10000);
    event.controls = MAP_WINDOW_SPOTS.iter().map(|(id, kind, x, y)| Control::new(ControlID::new(*id), *id, *kind, point(*x, *y))).collect();
    event.courses = [("a", "地図 A"), ("b", "地図 B")]
        .into_iter()
        .map(|(id, name)| {
            let mut course = Course::new(CourseID::new(id), name, 10000);
            course.elements = MAP_WINDOW_SPOTS
                .iter()
                .map(|(spot, ..)| CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{id}-{spot}")), ControlID::new(*spot))))
                .collect();
            course
        })
        .collect();
    let mut random = counting_ids();
    let sheet = add_sheet(&mut event, &mut random);
    rename_sheet(&mut event, &sheet, "練習").expect("the sheet exists");
    with_sheet_context(|context| {
        for index in 0..windows_of_a {
            let at = PaperPoint::new(70.0 + index as f64 * 2.0, 100.0);
            add_window(&mut event, &sheet, NewWindow { course: Some(&CourseID::new("a")), range: None, at: Some(at) }, context, &mut random).expect("a window");
        }
        add_window(&mut event, &sheet, NewWindow { course: Some(&CourseID::new("b")), range: None, at: Some(PaperPoint::new(200.0, 100.0)) }, context, &mut random)
            .expect("a window");
    });
    (event, sheet)
}

pub fn map_window_canvas(windows_of_a: usize) -> Canvas {
    let (event, _) = map_window_event(windows_of_a);
    let mut canvas = Canvas::new(event, 3.0);
    canvas.model.set_course_id(Some(CourseID::new("a")));
    canvas.model.enter(Stage::Output);
    canvas
}

pub const SPLIT_SPOTS: [(&str, &str, ControlKind, f64, f64); 6] = [
    ("s", "S1", ControlKind::Start, 10.0, -10.0),
    ("a", "31", ControlKind::Control, 30.0, -15.0),
    ("b", "32", ControlKind::Control, 50.0, -20.0),
    ("m", "M1", ControlKind::MapExchange, 60.0, -40.0),
    ("c", "33", ControlKind::Control, 40.0, -50.0),
    ("f", "F1", ControlKind::Finish, 20.0, -60.0),
];

pub fn visiting_course(name: &str, visits: &[&str]) -> Course {
    let mut course = Course::new(CourseID::new(name), name, 10000);
    let mut seen: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    course.elements = visits
        .iter()
        .map(|visit| {
            let count = seen.entry(visit).or_insert(0);
            *count += 1;
            let suffix = if *count > 1 { format!("-{count}") } else { String::new() };
            CourseElement::Control(CourseControl::new(CourseControlID::new(format!("{name}-{visit}{suffix}")), ControlID::new(*visit)))
        })
        .collect();
    course.print_area = Some(MapRect::new(0.0, -70.0, 70.0, 0.0));
    course
}

pub fn flip_event() -> Event {
    let mut event = Event::new("Split", 10000);
    event.controls = SPLIT_SPOTS.iter().map(|(id, code, kind, x, y)| Control::new(ControlID::new(*id), *code, *kind, point(*x, *y))).collect();
    event.courses = vec![visiting_course("フリップ練習", &["s", "a", "b", "m", "c", "a", "f"]), visiting_course("交換", &["s", "m", "a", "m", "f"])];
    event
}

pub fn split_canvas(points_per_mm: f64) -> Canvas {
    let mut event = flip_event();
    let flip = CourseID::new("フリップ練習");
    omstr_edit::split_editing::insert_split(&mut event, &CourseControlID::new("フリップ練習-a"), &flip).expect("a split");
    omstr_edit::split_editing::insert_split(&mut event, &CourseControlID::new("フリップ練習-a-2"), &flip).expect("a split");
    let mut canvas = Canvas::new(event, points_per_mm);
    canvas.model.set_course_id(Some(flip));
    canvas.model.set_stage(Stage::Course);
    canvas
}

pub fn mid(rect: &omstr_path::Rect) -> MapPoint {
    point(rect.mid_x(), rect.mid_y())
}
