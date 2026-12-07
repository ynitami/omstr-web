use omstr_edit::document_state::map_windows::DescriptionCorner;
use omstr_edit::document_state::symbol_hiding::HiddenSymbolsBadge;
use omstr_edit::symbol_hiding_editing::{SymbolHidingNotice, SymbolHidingNoticeKind};
use omstr_edit::symbol_hiding_list::{HidingColumn, SymbolGroupKind};

#[test]
fn every_hiding_column_has_the_title_of_the_swift_source() {
    let swift = [(HidingColumn::Everywhere, "全体で隠す"), (HidingColumn::InWhite, "白で隠す")];
    assert_eq!(HidingColumn::ALL.to_vec(), swift.iter().map(|(column, _)| *column).collect::<Vec<_>>());
    for (column, title) in swift {
        assert_eq!(column.title(), title);
    }
}

#[test]
fn every_symbol_group_has_the_title_of_the_swift_source() {
    let swift = [
        (SymbolGroupKind::Hundreds(1), "地形 1xx"),
        (SymbolGroupKind::Hundreds(2), "岩と石 2xx"),
        (SymbolGroupKind::Hundreds(3), "水と湿地 3xx"),
        (SymbolGroupKind::Hundreds(4), "植生 4xx"),
        (SymbolGroupKind::Hundreds(5), "人工物 5xx"),
        (SymbolGroupKind::Hundreds(6), "技術記号 6xx"),
        (SymbolGroupKind::Hundreds(7), "コースの記号 7xx"),
        (SymbolGroupKind::Hundreds(9), "9xx"),
        (SymbolGroupKind::OutsideCategories, "区分の外"),
        (SymbolGroupKind::MissingFromMap, "地図に無い記号"),
    ];
    assert_eq!(swift.len(), 10);
    for (kind, title) in swift {
        assert_eq!(kind.title(), title);
    }
}

#[test]
fn every_hidden_symbols_badge_has_the_text_of_the_swift_source() {
    let swift = [
        (HiddenSymbolsBadge::Hiding(3), "記号を 3 個隠しています"),
        (HiddenSymbolsBadge::DrawingEverything, "隠した記号も描いています"),
        (HiddenSymbolsBadge::Redrawing, "描き直しています…"),
        (HiddenSymbolsBadge::OmittingNorthLines { hidden: 2, remaining_underlays: false }, "記号を 2 個隠しています・磁北線なし"),
        (HiddenSymbolsBadge::OmittingNorthLines { hidden: 0, remaining_underlays: false }, "磁北線を描いていません"),
        (HiddenSymbolsBadge::OmittingNorthLines { hidden: 0, remaining_underlays: true }, "磁北線を描いていません・消せない下絵あり"),
        (HiddenSymbolsBadge::DrawingNorthLinesOnScreen { hides_symbols: true }, "画面だけ隠した記号と磁北線も出しています"),
        (HiddenSymbolsBadge::DrawingNorthLinesOnScreen { hides_symbols: false }, "画面だけ磁北線も出しています"),
    ];
    assert_eq!(swift.len(), 8);
    for (badge, text) in swift {
        assert_eq!(badge.text(), text);
    }
}

#[test]
fn every_description_corner_has_the_title_of_the_swift_source() {
    let swift = [
        (DescriptionCorner::TopLeft, "左上"),
        (DescriptionCorner::TopRight, "右上"),
        (DescriptionCorner::BottomLeft, "左下"),
        (DescriptionCorner::BottomRight, "右下"),
        (DescriptionCorner::Free, "自由"),
    ];
    assert_eq!(DescriptionCorner::CORNERS.to_vec(), swift[..4].iter().map(|(corner, _)| *corner).collect::<Vec<_>>());
    for (corner, title) in swift {
        assert_eq!(corner.title(), title);
    }
}

#[test]
fn every_symbol_hiding_notice_has_the_message_of_the_swift_source() {
    let swift = [
        (SymbolHidingNoticeKind::HidesNorthLineSymbols, "磁北線の記号も隠しています"),
        (SymbolHidingNoticeKind::HidesSafetySymbols(vec!["709".to_string(), "520".to_string()]), "⚠ 安全にかかわる記号を隠しています（709、520）"),
    ];
    assert_eq!(swift.len(), 2);
    for (kind, message) in swift {
        assert_eq!(SymbolHidingNotice { kind }.message(), message);
    }
}
