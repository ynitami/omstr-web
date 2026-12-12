#![allow(clippy::type_complexity, reason = "期待の表の一行をタプルで並べ、ループの頭で名前を付ける")]

use omstr_wasm::CanvasSession;
use serde_json::Value;

const SWIFT_STAGE_DOCKS: [(u32, &[(&str, &str, &str)]); 4] = [
    (1, &[("select", "選ぶ", "V"), ("register", "位置合わせ", "R"), ("latLong", "緯度経度", "L")]),
    (
        2,
        &[
            ("select", "選ぶ", "V"),
            ("control", "コントロール", "C"),
            ("start", "スタート", "S"),
            ("finish", "ゴール", "F"),
            ("mapExchange", "地図交換", "X"),
            ("mapIssue", "地図受け取り", "I"),
            ("curve", "曲線", "U"),
            ("gap", "線を切る", "G"),
            ("markedRoute", "マーク", "M"),
        ],
    ),
    (3, &[("select", "選ぶ", "V"), ("addWhite", "白を足す", "W"), ("removeWhite", "白を消す", "E"), ("special", "特設", "P"), ("custom", "カスタム", "K")]),
    (4, &[("select", "選ぶ", "V"), ("printArea", "印刷範囲", "A"), ("descriptionTable", "定義表", "D")]),
];

const SWIFT_PAPER_DOCK: [(&str, &str, &str); 2] = [("select", "選ぶ", "V"), ("window", "窓", "O")];

const SWIFT_SLOTS_WITH_A_LIST: [&str; 4] = ["addWhite", "removeWhite", "special", "custom"];

fn listed(json: String) -> Vec<(String, String, String, String, bool)> {
    let slots: Vec<Value> = serde_json::from_str(&json).unwrap();
    slots
        .iter()
        .map(|slot| {
            (
                slot["name"].as_str().unwrap().to_string(),
                slot["label"].as_str().unwrap().to_string(),
                slot["key"].as_str().unwrap().to_string(),
                slot["title"].as_str().unwrap().to_string(),
                slot["hasList"].as_bool().unwrap(),
            )
        })
        .collect()
}

fn expected(rows: &[(&str, &str, &str)]) -> Vec<(String, String, String, String, bool)> {
    rows.iter()
        .map(|(name, label, key)| (name.to_string(), label.to_string(), key.to_string(), format!("{label}（{key}）"), SWIFT_SLOTS_WITH_A_LIST.contains(name)))
        .collect()
}

#[test]
fn the_dock_slots_match_swifts_dock_table() {
    for (stage, rows) in SWIFT_STAGE_DOCKS {
        assert_eq!(listed(CanvasSession::dock_table(stage, false).unwrap()), expected(rows), "段階 {stage}");
    }
    assert_eq!(listed(CanvasSession::dock_table(4, true).unwrap()), expected(&SWIFT_PAPER_DOCK));
}
