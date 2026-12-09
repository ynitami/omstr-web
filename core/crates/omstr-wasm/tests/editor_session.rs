use omstr_edit::event_editing::{add_control, add_course, insert_into};
use omstr_model::event::{ControlKind, Event, Underlay, UnderlayID, UnderlayKind};
use omstr_model::primitives::MapPoint;
use omstr_model::project_format::ProjectFormat;
use omstr_wasm::{counting_ids, CanvasSession};
use serde_json::Value;

const TOLERANCE: f64 = 4.0 / 3.0;

fn repository(path: &str) -> Vec<u8> {
    std::fs::read(format!("{}/../../../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn course_event() -> Event {
    let mut event = Event::new("Two", 10000);
    let mut ids = counting_ids();
    let course = add_course(&mut event, "A", 10000, &mut ids);
    for (kind, x, y) in [(ControlKind::Start, 0.0, 0.0), (ControlKind::Control, 40.0, -10.0), (ControlKind::Control, 80.0, 0.0), (ControlKind::Finish, 100.0, -30.0)] {
        let control = add_control(&mut event, kind, MapPoint::new(x, y), None, &mut ids);
        insert_into(&mut event, &control, &course, None, &mut ids).unwrap();
    }
    event
}

fn session(event: Event) -> CanvasSession {
    CanvasSession::open(event, counting_ids())
}

fn fixture(path: &str) -> CanvasSession {
    let mut session = session(ProjectFormat::decode(&repository(path)).unwrap());
    session.use_japanese_fonts(repository("fonts/BIZUDGothic-Regular.ttf"), repository("fonts/BIZUDGothic-Bold.ttf")).unwrap();
    session
}

fn state(session: &CanvasSession) -> Value {
    serde_json::from_str(&session.editor_state()).unwrap()
}

fn json(text: String) -> Value {
    serde_json::from_str(&text).unwrap()
}

struct Ledger {
    changed: Vec<&'static str>,
}

impl Ledger {
    fn agrees(&mut self, session: &mut CanvasSession, what: &'static str, call: impl FnOnce(&mut CanvasSession)) {
        let (document, revision) = (session.committed_project().unwrap(), session.revision());
        call(session);
        let (after, raised) = (session.committed_project().unwrap(), session.revision());
        let changed = after != document;
        assert_eq!(changed, raised > revision, "{what}: 文書が変わった {changed}、数え口 {revision} → {raised}");
        if changed {
            self.changed.push(what);
        }
    }
}

fn menu_index(menu: &Value, title: &str) -> u32 {
    fn find(entries: &Value, title: &str) -> Option<u64> {
        entries.as_array()?.iter().find_map(|entry| match entry["kind"].as_str()? {
            "item" if entry["title"] == title => entry["index"].as_u64(),
            "submenu" => find(&entry["items"], title),
            _ => None,
        })
    }
    find(&menu["entries"], title).unwrap_or_else(|| panic!("{title} が無い: {menu}")) as u32
}

#[test]
fn every_editing_call_counts_exactly_when_the_document_changes() {
    let mut ledger = Ledger { changed: Vec::new() };
    let mut map = session(course_event());
    ledger.agrees(&mut map, "段階 2 に入る", |s| s.enter_stage(2).unwrap());
    ledger.agrees(&mut map, "コントロールの道具", |s| assert_eq!(s.choose_slot("control").unwrap(), None));
    ledger.agrees(&mut map, "置く", |s| {
        s.press_with(50.0, 30.0, TOLERANCE, 1, false, false).unwrap();
        s.release();
    });
    ledger.agrees(&mut map, "選ぶ道具", |s| assert_eq!(s.choose_slot("select").unwrap(), None));
    map.press_with(40.0, -10.0, TOLERANCE, 1, false, false).unwrap();
    for x in [41.0, 43.0, 46.0] {
        ledger.agrees(&mut map, "引いている途中", |s| {
            s.drag_to(x, -10.0);
        });
    }
    ledger.agrees(&mut map, "離す", |s| {
        s.release();
    });
    ledger.agrees(&mut map, "⇧クリック", |s| {
        s.press_with(80.0, 0.0, TOLERANCE, 1, true, false).unwrap();
        s.release();
    });
    ledger.agrees(&mut map, "⌥ドラッグ", |s| {
        s.press_with(80.0, 0.0, TOLERANCE, 1, false, true).unwrap();
        s.drag_to(80.0, 20.0);
        s.release();
    });
    let menu = json(map.open_menu(46.0, -10.0, TOLERANCE));
    ledger.agrees(&mut map, "メニューの複製", |s| {
        s.choose_menu(menu_index(&menu, "複製")).unwrap();
    });
    let menu = json(map.open_menu(46.0, -10.0, TOLERANCE));
    ledger.agrees(&mut map, "メニューのコントロールを消す", |s| {
        s.choose_menu(menu_index(&menu, "コントロールを消す…")).unwrap();
    });
    ledger.agrees(&mut map, "押して選ぶ", |s| {
        s.click_at(80.0, 0.0, TOLERANCE).unwrap();
    });
    ledger.agrees(&mut map, "矢印", |s| {
        s.arrow_key(0.0, 1.0);
    });
    ledger.agrees(&mut map, "Delete", |s| {
        s.delete_key();
    });
    ledger.agrees(&mut map, "Esc", CanvasSession::escape);
    ledger.agrees(&mut map, "字のキー", |s| {
        s.letter_key("c");
    });
    ledger.agrees(&mut map, "コースを足す", CanvasSession::add_course);
    ledger.agrees(&mut map, "前のコース", |s| s.step_course(-1));
    ledger.agrees(&mut map, "すべてのコントロール", |s| s.choose_course(None));
    ledger.agrees(&mut map, "取り消し", |s| {
        s.undo();
    });
    ledger.agrees(&mut map, "やり直し", |s| {
        s.redo();
    });
    ledger.agrees(&mut map, "段階 3 に入る", |s| s.enter_stage(3).unwrap());
    ledger.agrees(&mut map, "特設の道具", |s| assert_eq!(s.choose_slot("special").unwrap(), None));
    for (x, y) in [(10.0, 10.0), (20.0, 10.0), (30.0, 20.0)] {
        ledger.agrees(&mut map, "線の点", |s| {
            s.press_with(x, y, TOLERANCE, 1, false, false).unwrap();
            s.release();
        });
    }
    ledger.agrees(&mut map, "Return", |s| {
        s.return_key();
    });
    for expected in ["置く", "離す", "⌥ドラッグ", "メニューの複製", "メニューのコントロールを消す", "Delete", "コースを足す", "取り消し", "やり直し", "Return"] {
        assert!(ledger.changed.contains(&expected), "{expected} で文書が変わらなかった: {:?}", ledger.changed);
    }
    for unchanged in ["段階 2 に入る", "引いている途中", "⇧クリック", "押して選ぶ", "矢印", "Esc", "字のキー", "前のコース", "すべてのコントロール"] {
        assert!(!ledger.changed.contains(&unchanged), "{unchanged} で文書が変わった");
    }

    let mut windows = fixture("fixtures/canvas-scenes/tags-map-windows/project.json");
    let sheets: Vec<Value> = serde_json::from_str(&windows.sheets()).unwrap();
    let sheet = sheets[0]["id"].as_str().unwrap().to_string();
    let window = sheets[0]["windows"][0].as_str().unwrap().to_string();
    ledger.agrees(&mut windows, "段階 4 に入る", |s| s.enter_stage(4).unwrap());
    ledger.agrees(&mut windows, "紙で見る", |s| s.show_paper(&sheet, Some(window.clone())));
    ledger.agrees(&mut windows, "窓を選ぶ", |s| s.select_window(&sheet, Some(window.clone())));
    assert!(state(&windows)["paper"].as_bool().unwrap());
    ledger.agrees(&mut windows, "窓を矢印で動かす", |s| {
        assert!(s.arrow_key(1.0, 0.0));
    });
    ledger.agrees(&mut windows, "窓を Delete で消す", |s| {
        s.delete_key();
    });
    ledger.agrees(&mut windows, "白を濃くする", |s| {
        let course = state(s)["courses"][0]["id"].as_str().unwrap().to_string();
        s.set_white_opacity(&course, 40.0).unwrap();
    });
    for expected in ["窓を矢印で動かす", "窓を Delete で消す", "白を濃くする"] {
        assert!(ledger.changed.contains(&expected), "{expected} で文書が変わらなかった: {:?}", ledger.changed);
    }
}

#[test]
fn a_drag_in_progress_leaves_the_saved_document_where_it_was() {
    let mut map = session(course_event());
    map.enter_stage(2).unwrap();
    let before = map.committed_project().unwrap();
    map.press_with(40.0, -10.0, TOLERANCE, 1, false, false).unwrap();
    map.drag_to(45.0, -10.0);
    map.drag_to(60.0, -10.0);
    assert!(state(&map)["previewing"].as_bool().unwrap());
    assert_eq!(map.committed_project().unwrap(), before);
    assert_eq!(map.revision(), 0.0);
    map.release();
    assert_ne!(map.committed_project().unwrap(), before);
    assert_eq!(map.revision(), 1.0);
}

fn tag_centre(rect: &Value) -> (f64, f64) {
    let r: Vec<f64> = rect.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0)
}

#[test]
fn hits_and_clicks_name_the_window_tag_the_split_tag_the_control_and_the_empty_map() {
    let mut windows = fixture("fixtures/canvas-scenes/tags-map-windows/project.json");
    windows.enter_stage(4).unwrap();
    let tags = json(windows.window_tags(3.0).unwrap());
    let (x, y) = tag_centre(&tags[0]["rect"]);
    let hit = json(windows.hit_test(x, y, TOLERANCE).unwrap());
    assert_eq!(hit["kind"], "windowTag", "{hit}");
    assert!(hit["canvas"]["windowTag"]["window"].is_string());
    assert!(hit["canvas"]["splitTag"].is_null());
    let clicked = json(windows.click_at(x, y, TOLERANCE).unwrap());
    assert_eq!(clicked["kind"], "windowTag");
    assert_eq!(clicked["outcome"]["kind"], "opened");

    let mut splits = fixture("fixtures/canvas-scenes/tags-splits/project.json");
    splits.enter_stage(2).unwrap();
    let courses: Vec<String> = state(&splits)["courses"].as_array().unwrap().iter().map(|course| course["id"].as_str().unwrap().to_string()).collect();
    let tags = courses
        .into_iter()
        .map(|course| {
            splits.choose_course(Some(course));
            json(splits.split_tags(3.0).unwrap())
        })
        .find(|tags| !tags.as_array().unwrap().is_empty())
        .expect("分割の札のあるコース");
    let (x, y) = tag_centre(&tags[0]["rect"]);
    let hit = json(splits.hit_test(x, y, TOLERANCE).unwrap());
    assert_eq!(hit["kind"], "splitTag", "{hit}");
    assert!(hit["canvas"]["splitTag"].is_string());
    assert!(hit["canvas"]["windowTag"].is_null());

    let mut map = session(course_event());
    map.enter_stage(2).unwrap();
    let hit = json(map.hit_test(40.0, -10.0, TOLERANCE).unwrap());
    assert_eq!(hit["kind"], "control", "{hit}");
    assert_eq!(hit["picked"]["kind"], "control");
    let clicked = json(map.click_at(40.0, -10.0, TOLERANCE).unwrap());
    assert_eq!(clicked["kind"], "control");
    assert_eq!(clicked["outcome"]["kind"], "done");
    assert_eq!(clicked["selection"]["kind"], "control");
    let empty = json(map.hit_test(40.0, 60.0, TOLERANCE).unwrap());
    assert_eq!(empty["kind"], "empty", "{empty}");
    assert!(empty["picked"].is_null());
    let clicked = json(map.click_at(40.0, 60.0, TOLERANCE).unwrap());
    assert_eq!(clicked["kind"], "empty");
    assert!(clicked["selection"].is_null());
}

fn with_two_underlays() -> Event {
    let mut event = course_event();
    for id in ["reference", "second"] {
        event.underlays.push(Underlay::new(UnderlayID::new(id), UnderlayKind::Image, format!("{id}.png")));
    }
    event.reference_underlay_id = Some(UnderlayID::new("reference"));
    event
}

#[test]
fn the_registration_and_latitude_tools_leave_the_document_alone() {
    let mut map = session(with_two_underlays());
    map.enter_stage(1).unwrap();
    let before = map.committed_project().unwrap();
    assert_eq!(map.choose_slot("register").unwrap(), None);
    assert!(state(&map)["registering"].as_bool().unwrap());
    map.press_with(10.0, 10.0, TOLERANCE, 1, false, false).unwrap();
    assert_eq!(json(map.release()), serde_json::json!({ "kind": "later", "work": "registrationClick" }));
    assert_eq!(map.committed_project().unwrap(), before);
    assert_eq!(map.revision(), 0.0);
    assert_eq!(map.choose_slot("latLong").unwrap(), None);
    map.press_with(10.0, 10.0, TOLERANCE, 1, false, false).unwrap();
    assert_eq!(json(map.release()), serde_json::json!({ "kind": "done" }));
    assert_eq!(map.committed_project().unwrap(), before);
    assert_eq!(map.revision(), 0.0);
    assert_eq!(state(&map)["undo"]["count"], 0);
}

#[test]
fn each_dock_slot_chooses_the_tool_swift_chose() {
    let swift_tools: [(u32, &str, &str); 15] = [
        (1, "latLong", "緯度経度の点"),
        (2, "control", "コントロール"),
        (2, "start", "スタート"),
        (2, "finish", "ゴール"),
        (2, "mapExchange", "地図交換"),
        (2, "mapIssue", "地図受け取り"),
        (2, "curve", "曲線にする"),
        (2, "gap", "線を切る"),
        (2, "markedRoute", "マークトルート"),
        (3, "addWhite", "白を足す（長方形）"),
        (3, "removeWhite", "白を消す（長方形）"),
        (3, "special", "立入禁止の境界"),
        (4, "printArea", "印刷範囲"),
        (4, "descriptionTable", "定義表"),
        (4, "select", "選ぶ"),
    ];
    let mut map = session(course_event());
    for (stage, slot, label) in swift_tools {
        map.enter_stage(stage).unwrap();
        assert_eq!(map.choose_slot(slot).unwrap(), None, "{slot}");
        let now = state(&map);
        assert_eq!(now["tool"]["label"], label, "{slot}");
        assert_eq!(now["tool"]["slot"], slot);
    }
    map.enter_stage(1).unwrap();
    assert_eq!(map.choose_slot("register").unwrap().as_deref(), Some("位置を合わせる下絵がありません。基準の地図のほかに下絵を足してください"));
    map.enter_stage(3).unwrap();
    let before = state(&map)["tool"].clone();
    assert_eq!(map.choose_slot("custom").unwrap().as_deref(), Some("カスタムの記号がまだありません。「カスタム」のページで記号を作ってください"));
    assert_eq!(state(&map)["tool"], before);
}

#[test]
fn a_letter_chooses_only_a_tool_on_the_current_stages_dock() {
    let mut map = session(course_event());
    map.enter_stage(2).unwrap();
    assert_eq!(json(map.letter_key("w"))["taken"], false);
    assert_eq!(state(&map)["tool"]["slot"], "select");
    assert_eq!(json(map.letter_key("c"))["taken"], true);
    assert_eq!(state(&map)["tool"]["slot"], "control");
    assert_eq!(state(&map)["stage"], 2);
}
