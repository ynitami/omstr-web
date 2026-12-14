use omstr_edit::event_editing::{add_control, add_course, insert_into};
use omstr_edit::sheet_editing::{add_sheet, add_window, NewWindow, SheetContext};
use omstr_model::event::{ControlKind, Event};
use omstr_model::sheet::PaperPoint;
use omstr_model::primitives::MapPoint;
use omstr_wasm::{counting_ids, CanvasProbe, CanvasSession};
use serde_json::Value;

const TOLERANCE: f64 = 1.0;

fn escape_event() -> Event {
    let mut event = Event::new("Esc", 10000);
    let mut ids = counting_ids();
    let course = add_course(&mut event, "A", 10000, &mut ids);
    for (kind, x, y) in [(ControlKind::Start, 10.0, -12.0), (ControlKind::Control, 31.0, -9.0), (ControlKind::Finish, 6.0, -55.0)] {
        let control = add_control(&mut event, kind, MapPoint::new(x, y), None, &mut ids);
        insert_into(&mut event, &control, &course, None, &mut ids).unwrap();
    }
    let sheet = add_sheet(&mut event, &mut ids);
    let library = omstr_text::FontLibrary::latin_only();
    let context = SheetContext { library: &library, measures: &omstr_model::sheet_title::TitleMeasures::BUNDLED, catalog: omstr_model::symbology::CourseSymbolCatalog::isom2017_2() };
    add_window(&mut event, &sheet, NewWindow { course: Some(&course), range: None, at: Some(PaperPoint::new(70.0, 100.0)) }, &context, &mut ids).unwrap();
    event
}

fn state(session: &CanvasSession) -> Value {
    serde_json::from_str(&session.editor_state()).unwrap()
}

#[derive(Clone, Copy)]
enum Opened {
    PaperWindow,
    Card,
}

fn session(opened: Opened) -> CanvasSession {
    let mut session = CanvasSession::open(escape_event(), counting_ids());
    let course = state(&session)["courses"][0]["id"].as_str().unwrap().to_string();
    session.choose_course(Some(course));
    match opened {
        Opened::PaperWindow => {
            session.show_page("sheets").unwrap();
            let sheets: Value = serde_json::from_str(&session.sheets()).unwrap();
            let sheet = sheets[0]["id"].as_str().unwrap().to_string();
            let window = sheets[0]["windows"][0].as_str().unwrap().to_string();
            session.select_window(&sheet, Some(window));
        }
        Opened::Card => {
            session.enter_stage(2).unwrap();
            CanvasProbe::click(&mut session, 31.0, -9.0, TOLERANCE).unwrap();
        }
    }
    session
}

struct Row {
    name: &'static str,
    opened: Opened,
    origin: &'static str,
    info: Option<&'static str>,
    expects_window: bool,
    expects_card: bool,
}

#[test]
fn escape_closes_the_info_first_then_follows_the_order_of_its_origin() {
    let rows = [
        Row { name: "paper window with an info, from the canvas", opened: Opened::PaperWindow, origin: "canvas", info: Some("window-position"), expects_window: true, expects_card: false },
        Row { name: "paper window, from the canvas", opened: Opened::PaperWindow, origin: "canvas", info: None, expects_window: false, expects_card: false },
        Row { name: "paper window, from the card side", opened: Opened::PaperWindow, origin: "card", info: None, expects_window: true, expects_card: false },
        Row { name: "card with an info, from the card", opened: Opened::Card, origin: "card", info: Some("course-length"), expects_window: false, expects_card: true },
        Row { name: "card with an info, from the canvas", opened: Opened::Card, origin: "canvas", info: Some("course-length"), expects_window: false, expects_card: true },
        Row { name: "card, from the card", opened: Opened::Card, origin: "card", info: None, expects_window: false, expects_card: false },
    ];
    for row in rows {
        let mut session = session(row.opened);
        let before = state(&session);
        assert_eq!(before["selectedWindow"].is_string(), matches!(row.opened, Opened::PaperWindow), "{}: 用意", row.name);
        assert_eq!(before["card"].is_object(), matches!(row.opened, Opened::Card), "{}: 用意", row.name);
        if let Some(info) = row.info {
            session.toggle_info(info).unwrap();
            assert_eq!(state(&session)["page"]["openInfo"], info, "{}: 用意", row.name);
        }
        session.escape(row.origin).unwrap();
        let after = state(&session);
        assert_eq!(after["page"]["openInfo"], Value::Null, "{}", row.name);
        assert_eq!(after["selectedWindow"].is_string(), row.expects_window, "{}", row.name);
        assert_eq!(after["card"].is_object(), row.expects_card, "{}", row.name);
    }
}

#[derive(Clone, Copy, Debug)]
enum TraceScene {
    Tracing,
    KeptTrace,
    TraceCard,
}

fn trace_points(from: (f64, f64), to: (f64, f64)) -> Vec<(f64, f64)> {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let length = dx.hypot(dy);
    (0..=24)
        .map(|step| {
            let t = f64::from(step) / 24.0;
            let bulge = 4.0 * (std::f64::consts::PI * t).sin();
            (from.0 + dx * t - dy / length * bulge, from.1 + dy * t + dx / length * bulge)
        })
        .collect()
}

fn traced_session(scene: TraceScene) -> CanvasSession {
    let mut session = session(Opened::Card);
    session.close_card();
    session.choose_slot("curve").unwrap();
    let to = match scene {
        TraceScene::KeptTrace => (60.0, -30.0),
        TraceScene::Tracing | TraceScene::TraceCard => (6.0, -55.0),
    };
    let points = trace_points((31.0, -9.0), to);
    session.press_with(points[0].0, points[0].1, TOLERANCE, 1, 0).unwrap();
    for (x, y) in &points[1..] {
        session.drag_to(*x, *y);
    }
    if !matches!(scene, TraceScene::Tracing) {
        session.release();
    }
    session
}

struct TraceRow {
    scene: TraceScene,
    origin: &'static str,
    step_before: &'static str,
    undo_count: u64,
    expects_card: bool,
    expects_leg: bool,
}

#[test]
fn escape_stops_a_trace_then_drops_a_kept_trace_then_closes_only_the_trace_card() {
    let rows = [
        TraceRow { scene: TraceScene::Tracing, origin: "canvas", step_before: "tracing", undo_count: 0, expects_card: false, expects_leg: false },
        TraceRow { scene: TraceScene::Tracing, origin: "card", step_before: "tracing", undo_count: 0, expects_card: false, expects_leg: false },
        TraceRow { scene: TraceScene::KeptTrace, origin: "canvas", step_before: "keptTrace", undo_count: 0, expects_card: false, expects_leg: false },
        TraceRow { scene: TraceScene::KeptTrace, origin: "card", step_before: "keptTrace", undo_count: 0, expects_card: false, expects_leg: false },
        TraceRow { scene: TraceScene::TraceCard, origin: "canvas", step_before: "traceCard", undo_count: 1, expects_card: false, expects_leg: true },
        TraceRow { scene: TraceScene::TraceCard, origin: "card", step_before: "traceCard", undo_count: 1, expects_card: false, expects_leg: true },
    ];
    for row in rows {
        let name = format!("{:?}, from the {}", row.scene, row.origin);
        let mut session = traced_session(row.scene);
        assert_eq!(state(&session)["escapeStep"], row.step_before, "{name}: 用意");
        session.escape(row.origin).unwrap();
        let after = state(&session);
        assert_eq!(after["tracing"], false, "{name}");
        assert_ne!(after["escapeStep"], row.step_before, "{name}");
        assert_eq!(after["tool"]["slot"], "curve", "{name}");
        if matches!(row.scene, TraceScene::Tracing) {
            session.release();
        }
        let released = state(&session);
        assert_eq!(released["undo"]["count"], row.undo_count, "{name}");
        assert_eq!(released["card"].is_object(), row.expects_card, "{name}");
        assert_eq!(released["selection"]["kind"] == "leg", row.expects_leg, "{name}: {}", released["selection"]);
    }
}
