use omstr_edit::press_rules::{LegTool, PressTool, Stage};
use omstr_edit::tool::{CustomSymbolShape, MaskShapeKind, Tool};
use omstr_model::course_mask::MaskEditOperation;
use omstr_model::custom_objects::CustomSymbolID;
use omstr_model::event::ControlKind;
use omstr_model::symbology::CourseSymbolID;

struct Expected {
    tool: Tool,
    stage: Option<Stage>,
    press_tool: PressTool,
    label: &'static str,
    destination: &'static str,
    one_shot: bool,
    vertices: bool,
    places_on_click: bool,
}

#[expect(clippy::too_many_arguments, reason = "道具の表の一行を、どの行も同じ列の並びで書く")]
fn row(tool: Tool, stage: Option<Stage>, press_tool: PressTool, label: &'static str, destination: &'static str, one_shot: bool, vertices: bool, places_on_click: bool) -> Expected {
    Expected { tool, stage, press_tool, label, destination, one_shot, vertices, places_on_click }
}

fn custom(shape: CustomSymbolShape) -> Tool {
    Tool::Custom(CustomSymbolID::new("c"), shape)
}

fn swift_tools() -> Vec<Expected> {
    use CourseSymbolID as S;
    use MaskEditOperation as O;
    use MaskShapeKind as K;
    let white = Some(Stage::WhiteAndSpecial);
    let course = Some(Stage::Course);
    let adds = "段階 3 の台: 白を足す（W）の一覧";
    let removes = "段階 3 の台: 白を消す（E）の一覧";
    let special = "段階 3 の台: 特設（P）の一覧";
    let customs = "段階 3 の台: カスタム（K）の一覧";
    vec![
        row(Tool::Select, None, PressTool::Select, "選ぶ", "全段階の台の先頭（V）", false, false, false),
        row(Tool::Register, Some(Stage::Map), PressTool::Register, "位置合わせ", "段階 1 の台: 位置合わせ（R）。下絵の行の「対応点で合わせる」からも入る", false, false, true),
        row(Tool::GeoreferencePoint, Some(Stage::Map), PressTool::LatLong, "緯度経度の点", "段階 1 の台: 緯度経度（L）", false, false, true),
        row(Tool::Add(ControlKind::Control), course, PressTool::Control, "コントロール", "段階 2 の台: コントロール（C）", false, false, true),
        row(Tool::Add(ControlKind::Start), course, PressTool::CoursePoint, "スタート", "段階 2 の台: スタート（S）", true, false, true),
        row(Tool::Add(ControlKind::Finish), course, PressTool::CoursePoint, "ゴール", "段階 2 の台: ゴール（F）", true, false, true),
        row(Tool::Add(ControlKind::MapExchange), course, PressTool::CoursePoint, "地図交換", "段階 2 の台: 地図交換（X）", true, false, true),
        row(Tool::Add(ControlKind::MapIssue), course, PressTool::CoursePoint, "地図受け取り", "段階 2 の台: 地図受け取り（I）", true, false, true),
        row(Tool::Curve, course, PressTool::Leg(LegTool::Curve), "曲線にする", "段階 2 の台: 曲線（U）", false, false, false),
        row(Tool::Gap, course, PressTool::Leg(LegTool::Gap), "線を切る", "段階 2 の台: 線を切る（G）", false, false, false),
        row(Tool::MarkedRoute, course, PressTool::Leg(LegTool::MarkedRoute), "マークトルート", "段階 2 の台: マーク（M）", false, false, false),
        row(Tool::PrintArea, Some(Stage::Output), PressTool::PrintArea, "印刷範囲", "段階 4 の台: 印刷範囲（A）", false, false, true),
        row(Tool::DescriptionTable, Some(Stage::Output), PressTool::DescriptionTable, "定義表", "段階 4 の台: 定義表（D）", false, false, false),
        row(Tool::Special(S::OutOfBoundsBoundary), white, PressTool::VertexLine, "立入禁止の境界", special, false, true, true),
        row(Tool::Special(S::OutOfBoundsArea), white, PressTool::VertexArea, "立入禁止区域", special, false, true, true),
        row(Tool::Special(S::OutOfBoundsRoute), white, PressTool::VertexLine, "通行禁止の道", special, false, true, true),
        row(Tool::Special(S::CrossingPoint), white, PressTool::MapPoint, "通過点", special, true, false, true),
        row(Tool::Special(S::FirstAidPost), white, PressTool::MapPoint, "救護所", special, true, false, true),
        row(Tool::Special(S::RefreshmentPoint), white, PressTool::MapPoint, "給水所", special, true, false, true),
        row(Tool::Special(S::TemporaryConstruction), white, PressTool::VertexArea, "仮設物", special, false, true, true),
        row(Tool::MaskEdit(O::AddToWhiteRange, K::Polygon), white, PressTool::VertexArea, "白の範囲を足す（多角形）", adds, false, true, true),
        row(Tool::MaskEdit(O::AddToWhiteRange, K::Circle), white, PressTool::DragShape, "白の範囲を足す（円）", adds, false, false, true),
        row(Tool::MaskEdit(O::AddToWhiteRange, K::Rectangle), white, PressTool::DragShape, "白の範囲を足す（長方形）", adds, false, false, true),
        row(Tool::MaskEdit(O::RemoveFromWhiteRange, K::Polygon), white, PressTool::VertexArea, "白の範囲から除く（多角形）", removes, false, true, true),
        row(Tool::MaskEdit(O::RemoveFromWhiteRange, K::Circle), white, PressTool::DragShape, "白の範囲から除く（円）", removes, false, false, true),
        row(Tool::MaskEdit(O::RemoveFromWhiteRange, K::Rectangle), white, PressTool::DragShape, "白の範囲から除く（長方形）", removes, false, false, true),
        row(Tool::MaskEdit(O::AddWhite, K::Polygon), white, PressTool::VertexArea, "白を足す（多角形）", adds, false, true, true),
        row(Tool::MaskEdit(O::AddWhite, K::Circle), white, PressTool::DragShape, "白を足す（円）", adds, false, false, true),
        row(Tool::MaskEdit(O::AddWhite, K::Rectangle), white, PressTool::DragShape, "白を足す（長方形）", adds, false, false, true),
        row(Tool::MaskEdit(O::RemoveWhite, K::Polygon), white, PressTool::VertexArea, "白を消す（多角形）", removes, false, true, true),
        row(Tool::MaskEdit(O::RemoveWhite, K::Circle), white, PressTool::DragShape, "白を消す（円）", removes, false, false, true),
        row(Tool::MaskEdit(O::RemoveWhite, K::Rectangle), white, PressTool::DragShape, "白を消す（長方形）", removes, false, false, true),
        row(custom(CustomSymbolShape::Point), white, PressTool::MapPoint, "カスタムの点", customs, true, false, true),
        row(custom(CustomSymbolShape::Line), white, PressTool::VertexLine, "カスタムの線", customs, false, true, true),
        row(custom(CustomSymbolShape::Area), white, PressTool::VertexArea, "カスタムの面", customs, false, true, true),
        row(custom(CustomSymbolShape::Text), white, PressTool::MapPoint, "カスタムの文字", customs, true, false, true),
        row(Tool::Window, Some(Stage::Output), PressTool::Select, "窓", "段階 4 の紙の見方の台: 窓（O）", false, false, true),
    ]
}

fn case_index(tool: &Tool) -> usize {
    match tool {
        Tool::Select => 0,
        Tool::Add(_) => 1,
        Tool::Curve => 2,
        Tool::Gap => 3,
        Tool::MarkedRoute => 4,
        Tool::Special(_) => 5,
        Tool::PrintArea => 6,
        Tool::DescriptionTable => 7,
        Tool::Register => 8,
        Tool::GeoreferencePoint => 9,
        Tool::MaskEdit(_, _) => 10,
        Tool::Custom(_, _) => 11,
        Tool::Window => 12,
    }
}

#[test]
fn the_list_names_every_case_of_tool() {
    let mut seen: Vec<usize> = swift_tools().iter().map(|expected| case_index(&expected.tool)).collect();
    seen.sort();
    seen.dedup();
    assert_eq!(seen, (0..13).collect::<Vec<_>>());
    assert_eq!(swift_tools().len(), 37);
}

#[test]
fn every_tool_matches_the_swift_stage_press_tool_texts_and_kinds() {
    for expected in swift_tools() {
        let tool = &expected.tool;
        assert_eq!(tool.stage(), expected.stage, "{tool:?}");
        assert_eq!(tool.press_tool(), expected.press_tool, "{tool:?}");
        assert_eq!(tool.label(), expected.label, "{tool:?}");
        assert_eq!(tool.destination(), expected.destination, "{tool:?}");
        assert_eq!(tool.is_one_shot(), expected.one_shot, "{tool:?}");
        assert_eq!(tool.draws_by_vertices(), expected.vertices, "{tool:?}");
        assert_eq!(tool.places_on_click(), expected.places_on_click, "{tool:?}");
    }
}
