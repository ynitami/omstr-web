mod support;

use omstr_edit::custom_editing::{
    add_custom_color, add_custom_object, add_custom_symbol, layer_tier_label, move_custom_color, move_custom_object,
    move_custom_object_vertex, remove_custom_color, remove_custom_object, remove_custom_symbol, text_alignment_label,
    update_custom_color, update_custom_object, update_custom_symbol, CustomEditError, CustomGeometryReading, CustomLayersReading,
    CustomSymbolKindReading,
};
use omstr_edit::tool::CustomSymbolShape;
use omstr_model::custom_objects::{
    CustomColorID, CustomGeometry, CustomLayers, CustomObject, CustomObjectID, CustomSymbol, CustomSymbolID, CustomSymbolKind, CustomText,
    LayerTier, LineDash, TextAlignment,
};
use omstr_model::event::{Course, CourseID, Event};
use omstr_model::north_lines::RGBColor;
use omstr_model::primitives::MapPoint;

use support::ids;

fn event() -> Event {
    let mut event = Event::new("Custom", 10000);
    event.courses = vec![Course::new(CourseID::new("A"), "A", 10000)];
    event
}

fn symbol(name: &str, kind: CustomSymbolKind) -> CustomSymbol {
    CustomSymbol { id: CustomSymbolID::from_random_bytes(ids()), name: name.to_string(), kind }
}

fn object(symbol: &CustomSymbolID, geometry: CustomGeometry, text: Option<&str>, courses: Option<Vec<CourseID>>) -> CustomObject {
    CustomObject {
        id: CustomObjectID::from_random_bytes(ids()),
        symbol: symbol.clone(),
        geometry,
        rotation_degrees: 0.0,
        text: text.map(|string| CustomText { string: string.to_string(), alignment: TextAlignment::Left, size: None }),
        courses,
    }
}

fn point(x: f64, y: f64) -> MapPoint {
    MapPoint::new(x, y)
}

fn top_ids(event: &Event, tier: LayerTier) -> Vec<CustomColorID> {
    event.custom.colors_in(tier).into_iter().map(|color| color.id.clone()).collect()
}

fn positions(event: &Event, tier: LayerTier) -> Vec<i64> {
    event.custom.colors_in(tier).into_iter().map(|color| color.layer.position).collect()
}

#[test]
fn colors_keep_contiguous_positions_within_their_tier_when_moved_or_removed() {
    let mut event = event();
    let a = add_custom_color(&mut event, "a", RGBColor::BLACK, LayerTier::Top, &mut ids);
    let b = add_custom_color(&mut event, "b", RGBColor::BLACK, LayerTier::Top, &mut ids);
    let c = add_custom_color(&mut event, "c", RGBColor::BLACK, LayerTier::BelowUnderlay, &mut ids);
    assert_eq!(top_ids(&event, LayerTier::Top), [a.clone(), b.clone()]);

    move_custom_color(&mut event, &b, LayerTier::Top, 0).unwrap();
    assert_eq!(top_ids(&event, LayerTier::Top), [b.clone(), a.clone()]);
    assert_eq!(positions(&event, LayerTier::Top), [0, 1]);

    move_custom_color(&mut event, &b, LayerTier::BelowUnderlay, i64::MAX).unwrap();
    assert_eq!(top_ids(&event, LayerTier::BelowUnderlay), [c.clone(), b.clone()]);
    assert_eq!(positions(&event, LayerTier::Top), [0]);

    remove_custom_color(&mut event, &c).unwrap();
    assert_eq!(positions(&event, LayerTier::BelowUnderlay), [0]);
}

#[test]
fn colors_and_symbols_in_use_cannot_be_removed() {
    let mut event = event();
    let color = add_custom_color(&mut event, "c", RGBColor::BLACK, LayerTier::Top, &mut ids);
    let symbol = add_custom_symbol(&mut event, symbol("s", CustomSymbolKind::Point { color: color.clone(), diameter: 1.0 })).unwrap();
    let object = add_custom_object(&mut event, object(&symbol, CustomGeometry::Point(point(1.0, 1.0)), None, None)).unwrap();
    assert_eq!(remove_custom_color(&mut event, &color), Err(CustomEditError::ColorInUse(color.clone())));
    assert_eq!(remove_custom_symbol(&mut event, &symbol), Err(CustomEditError::SymbolInUse(symbol.clone())));
    remove_custom_object(&mut event, &object).unwrap();
    remove_custom_symbol(&mut event, &symbol).unwrap();
    remove_custom_color(&mut event, &color).unwrap();
    assert_eq!(event.custom, CustomLayers::default());
}

#[test]
fn symbols_and_objects_are_checked_against_their_kind() {
    let mut event = event();
    let color = add_custom_color(&mut event, "c", RGBColor::BLACK, LayerTier::Top, &mut ids);
    assert!(add_custom_symbol(&mut event, symbol("s", CustomSymbolKind::Line { color: color.clone(), width: 0.0, dash: LineDash::Solid })).is_err());
    assert!(add_custom_symbol(&mut event, symbol("s", CustomSymbolKind::Area { fill: None, border: None, border_width: 1.0 })).is_err());
    assert_eq!(
        add_custom_symbol(&mut event, symbol("s", CustomSymbolKind::Point { color: CustomColorID::new("none"), diameter: 1.0 })),
        Err(CustomEditError::NoSuchColor)
    );
    let area = add_custom_symbol(&mut event, symbol("a", CustomSymbolKind::Area { fill: Some(color.clone()), border: None, border_width: 0.0 })).unwrap();
    let text_kind =
        CustomSymbolKind::Text { color: color.clone(), font_name: "Hiragino Sans".into(), size: 4.0, bold: false, italic: false };
    let text = add_custom_symbol(&mut event, symbol("t", text_kind)).unwrap();
    let two = CustomGeometry::Path { points: vec![point(0.0, 0.0), point(1.0, 0.0)], closed: true };
    assert_eq!(add_custom_object(&mut event, object(&area, two, None, None)), Err(CustomEditError::GeometryDoesNotFitSymbol));
    assert_eq!(
        add_custom_object(&mut event, object(&text, CustomGeometry::Point(point(0.0, 0.0)), Some(" "), None)),
        Err(CustomEditError::EmptyText)
    );
    assert_eq!(
        add_custom_object(&mut event, object(&text, CustomGeometry::Point(point(0.0, 0.0)), Some("字"), Some(vec![CourseID::new("Z")]))),
        Err(CustomEditError::UnknownCourse(CourseID::new("Z")))
    );
    let triangle_geometry = CustomGeometry::Path { points: vec![point(0.0, 0.0), point(4.0, 0.0), point(0.0, 3.0)], closed: true };
    let triangle = add_custom_object(&mut event, object(&area, triangle_geometry, None, None)).unwrap();
    assert_eq!(
        update_custom_symbol(&mut event, &area, |symbol| {
            symbol.kind = CustomSymbolKind::Point { color: color.clone(), diameter: 1.0 };
            Ok(())
        }),
        Err(CustomEditError::GeometryDoesNotFitSymbol)
    );
    assert_eq!(
        update_custom_symbol(&mut event, &area, |symbol| {
            symbol.kind = CustomSymbolKind::Area { fill: None, border: Some(color.clone()), border_width: 0.3 };
            Ok(())
        }),
        Ok(())
    );

    move_custom_object(&mut event, &triangle, 2.0, -1.0).unwrap();
    move_custom_object_vertex(&mut event, &triangle, 2, point(9.0, 9.0)).unwrap();
    assert_eq!(
        event.custom.object(&triangle).map(|object| &object.geometry),
        Some(&CustomGeometry::Path { points: vec![point(2.0, -1.0), point(6.0, -1.0), point(9.0, 9.0)], closed: true })
    );
}

#[test]
fn a_refused_update_leaves_the_layers_unchanged() {
    let mut event = event();
    let color = add_custom_color(&mut event, "c", RGBColor::BLACK, LayerTier::Top, &mut ids);
    let symbol = add_custom_symbol(&mut event, symbol("s", CustomSymbolKind::Point { color: color.clone(), diameter: 1.0 })).unwrap();
    let placed = add_custom_object(&mut event, object(&symbol, CustomGeometry::Point(point(1.0, 1.0)), None, None)).unwrap();
    let before = event.custom.clone();
    let refused = update_custom_symbol(&mut event, &symbol, |symbol| {
        symbol.name = "changed".into();
        symbol.kind = CustomSymbolKind::Point { color: color.clone(), diameter: -1.0 };
        Ok(())
    });
    assert_eq!(refused, Err(CustomEditError::NonPositiveSize));
    assert_eq!(move_custom_object_vertex(&mut event, &placed, 0, point(5.0, 5.0)), Err(CustomEditError::GeometryDoesNotFitSymbol));
    assert_eq!(
        update_custom_object(&mut event, &placed, |object| {
            object.geometry = CustomGeometry::Point(point(7.0, 7.0));
            Err(CustomEditError::EmptyText)
        }),
        Err(CustomEditError::EmptyText)
    );
    assert_eq!(event.custom, before);
}

#[test]
fn an_update_keeps_the_id_and_reports_missing_entries() {
    let mut event = event();
    let color = add_custom_color(&mut event, "c", RGBColor::BLACK, LayerTier::Top, &mut ids);
    let symbol = add_custom_symbol(&mut event, symbol("s", CustomSymbolKind::Point { color: color.clone(), diameter: 1.0 })).unwrap();
    update_custom_symbol(&mut event, &symbol, |symbol| {
        symbol.id = CustomSymbolID::new("other");
        symbol.name = "renamed".into();
        Ok(())
    })
    .unwrap();
    assert_eq!(event.custom.symbol(&symbol).map(|symbol| symbol.name.as_str()), Some("renamed"));
    update_custom_color(&mut event, &color, Some("赤"), Some(RGBColor { red: 1.0, green: 0.0, blue: 0.0 })).unwrap();
    assert_eq!(event.custom.color(&color).map(|color| (color.name.as_str(), color.rgb.red)), Some(("赤", 1.0)));
    let missing_color = CustomColorID::new("missing");
    assert_eq!(update_custom_color(&mut event, &missing_color, None, None), Err(CustomEditError::NoSuchColor));
    assert_eq!(move_custom_color(&mut event, &missing_color, LayerTier::Top, 0), Err(CustomEditError::NoSuchColor));
    assert_eq!(remove_custom_color(&mut event, &missing_color), Err(CustomEditError::NoSuchColor));
    assert_eq!(update_custom_symbol(&mut event, &CustomSymbolID::new("missing"), |_| Ok(())), Err(CustomEditError::NoSuchSymbol));
    assert_eq!(remove_custom_symbol(&mut event, &CustomSymbolID::new("missing")), Err(CustomEditError::NoSuchSymbol));
    assert_eq!(remove_custom_object(&mut event, &CustomObjectID::new("missing")), Err(CustomEditError::NoSuchObject));
    assert_eq!(move_custom_object(&mut event, &CustomObjectID::new("missing"), 1.0, 1.0), Err(CustomEditError::NoSuchObject));
}

#[test]
fn a_negative_index_puts_the_color_first() {
    let mut event = event();
    let a = add_custom_color(&mut event, "a", RGBColor::BLACK, LayerTier::Top, &mut ids);
    let b = add_custom_color(&mut event, "b", RGBColor::BLACK, LayerTier::Top, &mut ids);
    move_custom_color(&mut event, &b, LayerTier::Top, -3).unwrap();
    assert_eq!(top_ids(&event, LayerTier::Top), [b, a]);
}

#[test]
fn the_kind_gives_its_shape_colors_and_sizes() {
    let fill = CustomColorID::new("fill");
    let border = CustomColorID::new("border");
    let dashed = CustomSymbolKind::Line { color: fill.clone(), width: 0.3, dash: LineDash::Dashed { dash: 2.0, gap: 1.0 } };
    assert_eq!((dashed.shape(), dashed.colors(), dashed.sizes()), (CustomSymbolShape::Line, vec![fill.clone()], vec![0.3, 2.0, 1.0]));
    let area = CustomSymbolKind::Area { fill: Some(fill.clone()), border: Some(border.clone()), border_width: 0.2 };
    assert_eq!((area.shape(), area.colors(), area.sizes()), (CustomSymbolShape::Area, vec![fill.clone(), border], vec![0.2]));
    let unbordered = CustomSymbolKind::Area { fill: Some(fill), border: None, border_width: 0.0 };
    assert_eq!(unbordered.sizes(), Vec::<f64>::new());
    assert!(CustomGeometry::Point(point(0.0, 0.0)).fits(CustomSymbolShape::Text));
    assert!(!CustomGeometry::Point(point(0.0, 0.0)).fits(CustomSymbolShape::Line));
    assert!(!CustomGeometry::Path { points: vec![point(0.0, 0.0)], closed: false }.fits(CustomSymbolShape::Point));
}

#[test]
fn every_layer_tier_has_the_label_of_the_swift_source() {
    let swift = [
        (LayerTier::BelowUnderlay, "下絵より下"),
        (LayerTier::BetweenUnderlayBands, "下絵の 2 つの帯の間（Lower purple と同じ段）"),
        (LayerTier::AboveUnderlayBelowUpperPurple, "下絵より上・Upper purple より下"),
        (LayerTier::Top, "最上段"),
    ];
    for (tier, label) in swift {
        assert_eq!(layer_tier_label(tier), label, "{tier:?}");
    }
}

#[test]
fn every_custom_symbol_shape_has_the_label_hint_and_minimum_of_the_swift_source() {
    let swift = [
        (CustomSymbolShape::Point, "点", "地図をクリックして置きます", 1),
        (CustomSymbolShape::Line, "線", "頂点をクリックし、ダブルクリックか Return で確定します", 2),
        (CustomSymbolShape::Area, "面", "頂点をクリックし、ダブルクリックか Return で確定します", 3),
        (CustomSymbolShape::Text, "文字", "地図をクリックして置きます", 1),
    ];
    assert_eq!(swift.map(|(shape, ..)| shape), CustomSymbolShape::ALL);
    for (shape, label, hint, minimum) in swift {
        assert_eq!((shape.label(), shape.hint(), shape.minimum_points()), (label, hint, minimum), "{shape:?}");
    }
}

#[test]
fn every_text_alignment_has_the_label_of_the_swift_source() {
    let swift = [(TextAlignment::Left, "左"), (TextAlignment::Centre, "中央"), (TextAlignment::Right, "右")];
    for (alignment, label) in swift {
        assert_eq!(text_alignment_label(alignment), label, "{alignment:?}");
    }
}

#[test]
fn every_custom_edit_error_has_the_description_of_the_swift_source() {
    let swift = [
        (CustomEditError::NoSuchColor, "色が見つかりません"),
        (CustomEditError::NoSuchSymbol, "記号が見つかりません"),
        (CustomEditError::NoSuchObject, "オブジェクトが見つかりません"),
        (CustomEditError::ColorInUse(CustomColorID::new("c")), "この色を使う記号があります。先に記号の色を変えるか、記号を消してください"),
        (CustomEditError::SymbolInUse(CustomSymbolID::new("s")), "この記号を使うオブジェクトが地図にあります。先にオブジェクトを消してください"),
        (CustomEditError::NonPositiveSize, "大きさは 0 より大きくしてください"),
        (CustomEditError::GeometryDoesNotFitSymbol, "記号の種類と形が合いません。線は 2 点以上、面は 3 点以上が要ります"),
        (CustomEditError::EmptyText, "文字を入れてください"),
        (CustomEditError::UnknownCourse(CourseID::new("Z")), "表示するコースに、無いコースが入っています"),
    ];
    for (error, description) in swift {
        assert_eq!(error.error_description(), description, "{error:?}");
    }
}

#[test]
fn a_text_needs_a_letter_and_a_positive_size() {
    let mut event = event();
    let color = add_custom_color(&mut event, "c", RGBColor::BLACK, LayerTier::Top, &mut ids);
    let kind = CustomSymbolKind::Text { color, font_name: "Hiragino Sans".into(), size: 4.0, bold: false, italic: false };
    let text = add_custom_symbol(&mut event, symbol("t", kind)).unwrap();
    let at = CustomGeometry::Point(point(0.0, 0.0));
    assert_eq!(add_custom_object(&mut event, object(&text, at.clone(), Some("\u{3000}\n\u{200B}"), None)), Err(CustomEditError::EmptyText));
    assert_eq!(add_custom_object(&mut event, object(&text, at.clone(), None, None)), Err(CustomEditError::EmptyText));
    let mut sized = object(&text, at.clone(), Some("字"), Some(vec![CourseID::new("A")]));
    sized.text.as_mut().unwrap().size = Some(0.0);
    assert_eq!(add_custom_object(&mut event, sized), Err(CustomEditError::NonPositiveSize));
    assert!(add_custom_object(&mut event, object(&text, at, Some("字"), Some(vec![CourseID::new("A")]))).is_ok());
}
