use omstr_model::course_mask::{MaskEditOperation, MaskShape};
use omstr_model::custom_objects::CustomSymbolID;
use omstr_model::event::ControlKind;
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_model::symbology::CourseSymbolID;

use crate::press_rules::{LegTool, PressTool, Stage};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MaskShapeKind {
    Polygon,
    Circle,
    Rectangle,
}

impl MaskShapeKind {
    pub const ALL: [MaskShapeKind; 3] = [MaskShapeKind::Polygon, MaskShapeKind::Circle, MaskShapeKind::Rectangle];
    pub const SMALLEST: f64 = 0.5;

    pub fn label(self) -> &'static str {
        match self {
            MaskShapeKind::Polygon => "多角形",
            MaskShapeKind::Circle => "円",
            MaskShapeKind::Rectangle => "長方形",
        }
    }

    pub fn of(shape: &MaskShape) -> MaskShapeKind {
        match shape {
            MaskShape::Polygon(_) => MaskShapeKind::Polygon,
            MaskShape::Circle { .. } => MaskShapeKind::Circle,
            MaskShape::Rectangle(_) => MaskShapeKind::Rectangle,
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            MaskShapeKind::Polygon => "頂点をクリックし、ダブルクリックか Return で閉じます。Esc で描きかけを捨てます",
            MaskShapeKind::Circle => "中心から外へドラッグして円を描きます",
            MaskShapeKind::Rectangle => "角から対角へドラッグして長方形を描きます",
        }
    }

    pub fn shape(self, start: MapPoint, end: MapPoint) -> Option<MaskShape> {
        match self {
            MaskShapeKind::Polygon => None,
            MaskShapeKind::Circle => {
                let radius = start.distance(&end);
                (radius >= MaskShapeKind::SMALLEST).then_some(MaskShape::Circle { center: start, radius })
            }
            MaskShapeKind::Rectangle => {
                let rect = MapRect::new(start.x.min(end.x), start.y.min(end.y), start.x.max(end.x), start.y.max(end.y));
                (rect.width() >= MaskShapeKind::SMALLEST && rect.height() >= MaskShapeKind::SMALLEST).then_some(MaskShape::Rectangle(rect))
            }
        }
    }
}

pub const MASK_EDIT_OPERATIONS: [MaskEditOperation; 4] =
    [MaskEditOperation::AddToWhiteRange, MaskEditOperation::RemoveFromWhiteRange, MaskEditOperation::AddWhite, MaskEditOperation::RemoveWhite];

pub fn mask_edit_operation_label(operation: MaskEditOperation) -> &'static str {
    match operation {
        MaskEditOperation::AddToWhiteRange => "白の範囲を足す",
        MaskEditOperation::RemoveFromWhiteRange => "白の範囲から除く",
        MaskEditOperation::AddWhite => "白を足す",
        MaskEditOperation::RemoveWhite => "白を消す",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CustomSymbolShape {
    Point,
    Line,
    Area,
    Text,
}

impl CustomSymbolShape {
    pub const ALL: [CustomSymbolShape; 4] = [CustomSymbolShape::Point, CustomSymbolShape::Line, CustomSymbolShape::Area, CustomSymbolShape::Text];

    pub fn label(self) -> &'static str {
        match self {
            CustomSymbolShape::Point => "点",
            CustomSymbolShape::Line => "線",
            CustomSymbolShape::Area => "面",
            CustomSymbolShape::Text => "文字",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            CustomSymbolShape::Point | CustomSymbolShape::Text => "地図をクリックして置きます",
            CustomSymbolShape::Line | CustomSymbolShape::Area => "頂点をクリックし、ダブルクリックか Return で確定します",
        }
    }

    pub fn minimum_points(self) -> usize {
        match self {
            CustomSymbolShape::Point | CustomSymbolShape::Text => 1,
            CustomSymbolShape::Line => 2,
            CustomSymbolShape::Area => 3,
        }
    }
}

pub struct SpecialSymbols;

impl SpecialSymbols {
    pub const ALL: [CourseSymbolID; 7] = [
        CourseSymbolID::OutOfBoundsBoundary,
        CourseSymbolID::OutOfBoundsArea,
        CourseSymbolID::OutOfBoundsRoute,
        CourseSymbolID::CrossingPoint,
        CourseSymbolID::FirstAidPost,
        CourseSymbolID::RefreshmentPoint,
        CourseSymbolID::TemporaryConstruction,
    ];
    pub const POINT_SYMBOLS: [CourseSymbolID; 3] = [CourseSymbolID::CrossingPoint, CourseSymbolID::FirstAidPost, CourseSymbolID::RefreshmentPoint];
    pub const AREA_SYMBOLS: [CourseSymbolID; 2] = [CourseSymbolID::OutOfBoundsArea, CourseSymbolID::TemporaryConstruction];

    pub fn label(symbol: CourseSymbolID) -> String {
        match symbol {
            CourseSymbolID::OutOfBoundsBoundary => "立入禁止の境界".to_string(),
            CourseSymbolID::OutOfBoundsArea => "立入禁止区域".to_string(),
            CourseSymbolID::OutOfBoundsRoute => "通行禁止の道".to_string(),
            CourseSymbolID::CrossingPoint => "通過点".to_string(),
            CourseSymbolID::FirstAidPost => "救護所".to_string(),
            CourseSymbolID::RefreshmentPoint => "給水所".to_string(),
            CourseSymbolID::TemporaryConstruction => "仮設物".to_string(),
            other => raw_value(other),
        }
    }

    pub fn is_point(symbol: CourseSymbolID) -> bool {
        SpecialSymbols::POINT_SYMBOLS.contains(&symbol)
    }

    pub fn is_area(symbol: CourseSymbolID) -> bool {
        SpecialSymbols::AREA_SYMBOLS.contains(&symbol)
    }

    pub fn minimum_points(symbol: CourseSymbolID) -> usize {
        if SpecialSymbols::is_point(symbol) {
            1
        } else if SpecialSymbols::is_area(symbol) {
            3
        } else {
            2
        }
    }
}

fn raw_value(symbol: CourseSymbolID) -> String {
    let name = format!("{symbol:?}");
    let mut characters = name.chars();
    characters.next().map(|first| first.to_lowercase().chain(characters).collect()).unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Tool {
    Select,
    Add(ControlKind),
    Curve,
    Gap,
    MarkedRoute,
    Special(CourseSymbolID),
    PrintArea,
    DescriptionTable,
    Register,
    GeoreferencePoint,
    MaskEdit(MaskEditOperation, MaskShapeKind),
    Custom(CustomSymbolID, CustomSymbolShape),
    Window,
}

impl Tool {
    pub fn case_index(&self) -> usize {
        match self {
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

    pub const CASE_COUNT: usize = 13;

    pub fn label(&self) -> String {
        match self {
            Tool::Select => "選ぶ".to_string(),
            Tool::Add(ControlKind::Start) => "スタート".to_string(),
            Tool::Add(ControlKind::Control) => "コントロール".to_string(),
            Tool::Add(ControlKind::Finish) => "ゴール".to_string(),
            Tool::Add(ControlKind::MapExchange) => "地図交換".to_string(),
            Tool::Add(ControlKind::MapIssue) => "地図受け取り".to_string(),
            Tool::Curve => "曲線にする".to_string(),
            Tool::Gap => "線を切る".to_string(),
            Tool::MarkedRoute => "マークトルート".to_string(),
            Tool::Special(symbol) => SpecialSymbols::label(*symbol),
            Tool::PrintArea => "印刷範囲".to_string(),
            Tool::DescriptionTable => "定義表".to_string(),
            Tool::Register => "位置合わせ".to_string(),
            Tool::GeoreferencePoint => "緯度経度の点".to_string(),
            Tool::MaskEdit(operation, shape) => format!("{}（{}）", mask_edit_operation_label(*operation), shape.label()),
            Tool::Custom(_, shape) => format!("カスタムの{}", shape.label()),
            Tool::Window => "窓".to_string(),
        }
    }

    pub fn mode_title(&self) -> String {
        match self {
            Tool::Select | Tool::Curve | Tool::Gap | Tool::MarkedRoute | Tool::Register => self.label(),
            Tool::Add(_) | Tool::Special(_) | Tool::GeoreferencePoint | Tool::Custom(_, _) => format!("{}を置く", self.label()),
            Tool::PrintArea => "印刷範囲を描く".to_string(),
            Tool::DescriptionTable => "定義表を動かす".to_string(),
            Tool::MaskEdit(_, _) => format!("{}を描く", self.label()),
            Tool::Window => "窓を足す".to_string(),
        }
    }

    pub fn hint(&self) -> &'static str {
        match self {
            Tool::Select => "コントロール・レッグ・番号をクリックするとカードが開き、ドラッグで動かします。選んだレッグの ＋ を押すか引くと曲げ点を足します",
            Tool::Add(_) => "地図をクリックして置きます。灰色の破線の円をクリックすると、そのコントロールがこのコースに入ります",
            Tool::Curve => "コントロールから引くと、次のレッグをなぞります。レッグを引くと曲げ、選んだレッグの ＋ を押すか引くと曲げ点を足します",
            Tool::Gap => "レッグのクリックした所に切れ目を入れます",
            Tool::MarkedRoute => "レッグをクリックして、マークトルートにするか外すかを切り替えます",
            Tool::Special(symbol) if SpecialSymbols::is_point(*symbol) => "地図をクリックして置きます",
            Tool::Special(_) => "頂点をクリックし、ダブルクリックか Return で確定します",
            Tool::PrintArea => "枠の辺や丸いつまみを引くと大きさが、枠の中を引くと位置が変わります。枠の外からドラッグすると描き直します",
            Tool::DescriptionTable => "地図の上の定義表をドラッグして動かします",
            Tool::Register => "下絵の点、基準の地図の同じ点の順にクリックします",
            Tool::GeoreferencePoint => "地図の点をクリックし、サイドバーに緯度経度を貼り付けます",
            Tool::MaskEdit(_, shape) => shape.hint(),
            Tool::Custom(_, shape) => shape.hint(),
            Tool::Window => "紙を押すと窓を足します",
        }
    }

    pub fn places_on_click(&self) -> bool {
        match self {
            Tool::Add(_)
            | Tool::Special(_)
            | Tool::PrintArea
            | Tool::Register
            | Tool::GeoreferencePoint
            | Tool::MaskEdit(_, _)
            | Tool::Custom(_, _)
            | Tool::Window => true,
            Tool::Select | Tool::Curve | Tool::Gap | Tool::MarkedRoute | Tool::DescriptionTable => false,
        }
    }

    pub fn press_tool(&self) -> PressTool {
        match self {
            Tool::Select => PressTool::Select,
            Tool::Add(ControlKind::Control) => PressTool::Control,
            Tool::Add(ControlKind::Start | ControlKind::Finish | ControlKind::MapExchange | ControlKind::MapIssue) => PressTool::CoursePoint,
            Tool::Curve => PressTool::Leg(LegTool::Curve),
            Tool::Gap => PressTool::Leg(LegTool::Gap),
            Tool::MarkedRoute => PressTool::Leg(LegTool::MarkedRoute),
            Tool::Special(symbol) if SpecialSymbols::is_point(*symbol) => PressTool::MapPoint,
            Tool::Special(symbol) if SpecialSymbols::is_area(*symbol) => PressTool::VertexArea,
            Tool::Special(_) => PressTool::VertexLine,
            Tool::PrintArea => PressTool::PrintArea,
            Tool::DescriptionTable => PressTool::DescriptionTable,
            Tool::Register => PressTool::Register,
            Tool::GeoreferencePoint => PressTool::LatLong,
            Tool::MaskEdit(_, MaskShapeKind::Polygon) => PressTool::VertexArea,
            Tool::MaskEdit(_, MaskShapeKind::Circle | MaskShapeKind::Rectangle) => PressTool::DragShape,
            Tool::Custom(_, CustomSymbolShape::Point | CustomSymbolShape::Text) => PressTool::MapPoint,
            Tool::Custom(_, CustomSymbolShape::Line) => PressTool::VertexLine,
            Tool::Custom(_, CustomSymbolShape::Area) => PressTool::VertexArea,
            Tool::Window => PressTool::Select,
        }
    }

    pub fn stage(&self) -> Option<Stage> {
        if *self == Tool::Window {
            return Some(Stage::Output);
        }
        self.press_tool().stage()
    }

    pub fn destination(&self) -> &'static str {
        match self {
            Tool::Select => "全段階の台の先頭（V）",
            Tool::Register => "段階 1 の台: 位置合わせ（R）。下絵の行の「対応点で合わせる」からも入る",
            Tool::GeoreferencePoint => "段階 1 の台: 緯度経度（L）",
            Tool::Add(ControlKind::Control) => "段階 2 の台: コントロール（C）",
            Tool::Add(ControlKind::Start) => "段階 2 の台: スタート（S）",
            Tool::Add(ControlKind::Finish) => "段階 2 の台: ゴール（F）",
            Tool::Add(ControlKind::MapExchange) => "段階 2 の台: 地図交換（X）",
            Tool::Add(ControlKind::MapIssue) => "段階 2 の台: 地図受け取り（I）",
            Tool::Curve => "段階 2 の台: 曲線（U）",
            Tool::Gap => "段階 2 の台: 線を切る（G）",
            Tool::MarkedRoute => "段階 2 の台: マーク（M）",
            Tool::MaskEdit(operation, _) if operation.adds() => "段階 3 の台: 白を足す（W）の一覧",
            Tool::MaskEdit(_, _) => "段階 3 の台: 白を消す（E）の一覧",
            Tool::Special(_) => "段階 3 の台: 特設（P）の一覧",
            Tool::Custom(_, _) => "段階 3 の台: カスタム（K）の一覧",
            Tool::PrintArea => "段階 4 の台: 印刷範囲（A）",
            Tool::DescriptionTable => "段階 4 の台: 定義表（D）",
            Tool::Window => "段階 4 の紙の見方の台: 窓（O）",
        }
    }

    pub fn is_one_shot(&self) -> bool {
        match self {
            Tool::Add(ControlKind::Start | ControlKind::Finish | ControlKind::MapExchange | ControlKind::MapIssue) => true,
            Tool::Special(symbol) => SpecialSymbols::is_point(*symbol),
            Tool::Custom(_, CustomSymbolShape::Point | CustomSymbolShape::Text) => true,
            Tool::Select
            | Tool::Add(ControlKind::Control)
            | Tool::Curve
            | Tool::Gap
            | Tool::MarkedRoute
            | Tool::PrintArea
            | Tool::DescriptionTable
            | Tool::Register
            | Tool::GeoreferencePoint
            | Tool::MaskEdit(_, _)
            | Tool::Custom(_, CustomSymbolShape::Line | CustomSymbolShape::Area)
            | Tool::Window => false,
        }
    }

    pub fn draws_by_vertices(&self) -> bool {
        self.press_tool().draws_by_vertex()
    }
}
