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
