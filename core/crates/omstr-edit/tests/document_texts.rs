mod support;

use omstr_edit::fork_editing::ElementContainer;
use omstr_edit::map_menu::MapMenuCommand;
use omstr_edit::map_press::{CardSubject, Gesture};
use omstr_edit::picking::Selection;
use omstr_edit::tool::{CustomSymbolShape, MaskShapeKind, Tool};
use omstr_model::course_mask::MaskEditOperation;
use omstr_model::custom_objects::CustomSymbolID;
use omstr_model::event::{ControlKind, LengthMeasure};
use omstr_model::symbology::CourseSymbolID;
use support::{point, App};

fn built() -> App {
    let mut app = App::new();
    app.build_course();
    app
}

#[test]
fn mode_titles_and_hints_read_as_in_c066669() {
    let custom = |shape| Tool::Custom(CustomSymbolID::new("c"), shape);
    let cases: Vec<(Tool, &str, &str)> = vec![
        (Tool::Select, "選ぶ", "コントロール・レッグ・番号をクリックするとカードが開き、ドラッグで動かします。選んだレッグの ＋ を押すか引くと曲げ点を足します"),
        (Tool::Add(ControlKind::MapIssue), "地図受け取りを置く", "地図をクリックして置きます。灰色の破線の円をクリックすると、そのコントロールがこのコースに入ります"),
        (Tool::Curve, "曲線にする", "コントロールから引くと、次のレッグをなぞります。レッグを引くと曲げ、選んだレッグの ＋ を押すか引くと曲げ点を足します"),
        (Tool::Gap, "線を切る", "レッグのクリックした所に切れ目を入れます"),
        (Tool::MarkedRoute, "マークトルート", "レッグをクリックして、マークトルートにするか外すかを切り替えます"),
        (Tool::Special(CourseSymbolID::RefreshmentPoint), "給水所を置く", "地図をクリックして置きます"),
        (Tool::Special(CourseSymbolID::OutOfBoundsBoundary), "立入禁止の境界を置く", "頂点をクリックし、ダブルクリックか Return で確定します"),
        (Tool::PrintArea, "印刷範囲を描く", "枠の辺や丸いつまみを引くと大きさが、枠の中を引くと位置が変わります。枠の外からドラッグすると描き直します"),
        (Tool::DescriptionTable, "定義表を動かす", "地図の上の定義表をドラッグして動かします"),
        (Tool::Register, "位置合わせ", "下絵の点、基準の地図の同じ点の順にクリックします"),
        (Tool::GeoreferencePoint, "緯度経度の点を置く", "地図の点をクリックし、サイドバーに緯度経度を貼り付けます"),
        (Tool::MaskEdit(MaskEditOperation::RemoveWhite, MaskShapeKind::Polygon), "白を消す（多角形）を描く", "頂点をクリックし、ダブルクリックか Return で閉じます。Esc で描きかけを捨てます"),
        (Tool::MaskEdit(MaskEditOperation::AddToWhiteRange, MaskShapeKind::Circle), "白の範囲を足す（円）を描く", "中心から外へドラッグして円を描きます"),
        (Tool::MaskEdit(MaskEditOperation::RemoveFromWhiteRange, MaskShapeKind::Rectangle), "白の範囲から除く（長方形）を描く", "角から対角へドラッグして長方形を描きます"),
        (custom(CustomSymbolShape::Text), "カスタムの文字を置く", "地図をクリックして置きます"),
        (custom(CustomSymbolShape::Area), "カスタムの面を置く", "頂点をクリックし、ダブルクリックか Return で確定します"),
        (Tool::Window, "窓を足す", "紙を押すと窓を足します"),
    ];
    for (tool, title, hint) in cases {
        assert_eq!(tool.mode_title(), title, "{tool:?}");
        assert_eq!(tool.hint(), hint, "{tool:?}");
    }
}

#[test]
fn card_titles_and_insertion_places_read_as_in_c066669() {
    let mut app = built();
    let placed: Vec<_> = app.course().course_controls().iter().map(|placed| placed.id.clone()).collect();
    let leg = Selection::Leg { from: placed[1].clone(), to: placed[2].clone() };
    assert_eq!(app.model.card_title(&CardSubject::Selection(leg)), "レッグ 31→32");
    let pool = app.controls()[1].id.clone();
    app.model.add_course();
    assert_eq!(app.model.card_title(&CardSubject::Selection(Selection::PoolControl(pool))), "コントロール 31（このコースに無い）");
    assert_eq!(app.model.insertion_target_title(), "先頭");
    assert_eq!(omstr_edit::document_state::card::group_title(3), "3 個を選択");
}

#[test]
fn the_bend_menu_title_and_the_delete_questions_read_as_in_c066669() {
    let mut app = built();
    let placed: Vec<_> = app.course().course_controls().iter().map(|placed| placed.id.clone()).collect();
    app.model.set_selection(Some(Selection::Leg { from: placed[1].clone(), to: placed[2].clone() }));
    app.model.insert_bend(point(55.0, -17.5));
    let bend = Selection::Bend { from: placed[1].clone(), to: placed[2].clone(), index: 0 };
    assert_eq!(app.model.menu_title(&bend), "曲げ点（レッグ 31→32）");
    let control = app.controls()[1].id.clone();
    assert_eq!(app.model.delete_control_question(&control), "このコントロールを消しますか");
    let shared = support::two_courses();
    let first = shared.courses[0].id.clone();
    let used = shared.controls[1].id.clone();
    let mut two = App::with(shared);
    two.model.set_course_id(Some(first));
    assert_eq!(two.model.delete_control_question(&used), "ほかに 1 コースで使っています。消しますか");
}

#[test]
fn undo_names_of_the_card_and_menu_edits_read_as_in_c066669() {
    let mut app = built();
    let placed: Vec<_> = app.course().course_controls().iter().map(|placed| placed.id.clone()).collect();
    let leg = Selection::Leg { from: placed[1].clone(), to: placed[2].clone() };

    app.model.set_tool(Tool::Gap);
    app.model.click(&app.input(point(55.0, -17.5)));
    app.model.set_tool(Tool::Select);
    let names = [
        (MapMenuCommand::ToggleMarkedRoute, "マークトルートにする"),
        (MapMenuCommand::ToggleMarkedRoute, "マークトルートを外す"),
        (MapMenuCommand::LengthMeasure(LengthMeasure::AlongPath), "測り方を変える"),
        (MapMenuCommand::ClearGaps, "切れ目を消す"),
        (MapMenuCommand::AddBendHere(point(55.0, -20.0)), "曲げ点を足す"),
    ];
    for (command, name) in names {
        app.model.run_menu(command, &leg);
        assert_eq!(app.model.undo_action_name(), Some(name));
    }
    let bend = Selection::Bend { from: placed[1].clone(), to: placed[2].clone(), index: 0 };
    app.model.run_menu(MapMenuCommand::Smooth, &bend);
    assert_eq!(app.model.undo_action_name(), Some("角とスムーズを切り替える"));
    app.model.run_menu(MapMenuCommand::Straighten, &leg);
    assert_eq!(app.model.undo_action_name(), Some("直線に戻す"));

    app.model.set_tool(Tool::PrintArea);
    app.model.released(Gesture::PrintArea { start: point(0.0, -80.0), current: point(100.0, 0.0) });
    assert_eq!(app.model.undo_action_name(), Some("印刷範囲を決める"));
    app.model.set_tool(Tool::Select);

    app.model.open_card_on(Selection::Control(placed[1].clone()));
    app.model.insert_fork_after_selection();
    assert_eq!(app.model.undo_action_name(), Some("分岐を入れる"));
    assert_eq!(app.model.message(), None);
    let course = app.course().id;
    app.model.set_insertion_target(None);
    let fork_at = app.course().elements.iter().position(|element| matches!(element, omstr_model::event::CourseElement::Fork(_))).unwrap();
    app.model.set_insertion_target(Some(omstr_edit::insertion_anchor::InsertionAnchor::new(
        ElementContainer::Course(course.clone()),
        omstr_edit::insertion_anchor::AnchorPosition::After { key: omstr_edit::insertion_anchor::ElementKey::of(&app.course().elements[fork_at]), occurrence: 0 },
    )));
    assert_eq!(app.model.insertion_target_title(), "分岐の後");
}

#[test]
fn undo_names_of_finishing_and_deleting_read_as_in_c066669() {
    let mut app = App::new();
    app.model.set_tool(Tool::Add(ControlKind::Control));
    app.click(10.0, -10.0);
    app.click(40.0, -20.0);
    let placed: Vec<_> = app.course().course_controls().iter().map(|placed| placed.id.clone()).collect();
    app.model.open_card_on(Selection::Control(placed[1].clone()));
    app.model.make_selected_control_finish();
    assert_eq!(app.model.undo_action_name(), Some("ゴールにする"));
    app.model.open_card_on(Selection::Control(placed[0].clone()));
    app.model.delete_selection();
    assert_eq!(app.model.undo_action_name(), Some("削除"));
    let control = app.controls()[0].id.clone();
    app.model.delete_control_everywhere(&control);
    assert_eq!(app.model.undo_action_name(), Some("コントロールを消す"));
}
