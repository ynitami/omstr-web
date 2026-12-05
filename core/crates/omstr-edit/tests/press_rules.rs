use omstr_edit::press_rules::{
    LegTool, Press, PressAction, PressGesture, PressModifiers, PressRefusal, PressTarget, PressTool, SectionCardAction, SectionCardButton,
    SectionCardRefusal, Stage,
};

use PressAction as A;
use PressGesture::{Click, Drag};
use PressTarget as T;
use PressTool as Tool;
use Stage::{Course, Map, Output, WhiteAndSpecial};

const CURVE: PressTool = Tool::Leg(LegTool::Curve);
const GAP: PressTool = Tool::Leg(LegTool::Gap);
const MARKED: PressTool = Tool::Leg(LegTool::MarkedRoute);

#[derive(Clone, Copy, Default)]
struct Flags {
    modifiers: PressModifiers,
    card_open: bool,
    drawing: bool,
    all_controls: bool,
    section_selected: bool,
    leg_touches_section: bool,
    leg_inside_section: bool,
    leg_off_main_line: bool,
    leg_has_bends: bool,
}

fn press(stage: Stage, tool: PressTool, target: PressTarget, gesture: PressGesture, flags: Flags) -> Press {
    Press {
        modifiers: flags.modifiers,
        card_open: flags.card_open,
        drawing: flags.drawing,
        all_controls: flags.all_controls,
        section_selected: flags.section_selected,
        leg_touches_section: flags.leg_touches_section,
        leg_inside_section: flags.leg_inside_section,
        leg_off_main_line: flags.leg_off_main_line,
        leg_has_bends: flags.leg_has_bends,
        ..Press::new(stage, tool, target, gesture)
    }
}

fn action(stage: Stage, tool: PressTool, target: PressTarget, gesture: PressGesture) -> PressAction {
    press(stage, tool, target, gesture, Flags::default()).action()
}

fn action_with(stage: Stage, tool: PressTool, target: PressTarget, gesture: PressGesture, flags: Flags) -> PressAction {
    press(stage, tool, target, gesture, flags).action()
}

fn with_modifiers(modifiers: PressModifiers) -> Flags {
    Flags { modifiers, ..Flags::default() }
}

fn card_open() -> Flags {
    Flags { card_open: true, ..Flags::default() }
}

fn drawing() -> Flags {
    Flags { drawing: true, ..Flags::default() }
}

fn all_controls() -> Flags {
    Flags { all_controls: true, ..Flags::default() }
}

fn leg_has_bends() -> Flags {
    Flags { leg_has_bends: true, ..Flags::default() }
}

#[test]
fn while_drawing_every_press_adds_a_point_even_on_symbols_and_legs() {
    assert_eq!(action_with(WhiteAndSpecial, Tool::VertexLine, T::Empty, Click, drawing()), A::AddVertex);
    assert_eq!(action_with(WhiteAndSpecial, Tool::VertexLine, T::Special, Click, drawing()), A::AddVertex);
    assert_eq!(action_with(WhiteAndSpecial, Tool::VertexArea, T::Leg, Click, drawing()), A::AddVertex);
    assert_eq!(
        action_with(WhiteAndSpecial, Tool::VertexLine, T::CustomObject, Click, Flags { card_open: true, drawing: true, ..Flags::default() }),
        A::AddVertex
    );
}

#[test]
fn pressing_the_last_point_ends_a_line_and_the_first_point_closes_an_area() {
    assert_eq!(action_with(WhiteAndSpecial, Tool::VertexLine, T::LastVertex, Click, drawing()), A::FinishDrawing);
    assert_eq!(action_with(WhiteAndSpecial, Tool::VertexLine, T::FirstVertex, Click, drawing()), A::AddVertex);
    assert_eq!(action_with(WhiteAndSpecial, Tool::VertexArea, T::FirstVertex, Click, drawing()), A::CloseDrawing);
    assert_eq!(action_with(WhiteAndSpecial, Tool::VertexArea, T::LastVertex, Click, drawing()), A::CloseDrawing);
}

#[test]
fn dragging_while_drawing_draws_the_next_segment() {
    assert_eq!(action_with(WhiteAndSpecial, Tool::VertexArea, T::Empty, Drag, drawing()), A::Draw);
    assert_eq!(action_with(WhiteAndSpecial, Tool::VertexArea, T::Special, Drag, drawing()), A::Draw);
}

#[test]
fn placing_and_drawing_tools_in_later_stages_ignore_the_course() {
    assert_eq!(action(WhiteAndSpecial, Tool::MapPoint, T::Leg, Click), A::Place);
    assert_eq!(action(WhiteAndSpecial, Tool::MapPoint, T::Control, Click), A::Place);
    assert_eq!(action(WhiteAndSpecial, Tool::DragShape, T::Control, Drag), A::Draw);
    assert_eq!(action(WhiteAndSpecial, Tool::VertexArea, T::Number, Click), A::AddVertex);
    assert_eq!(action(Output, Tool::PrintArea, T::Control, Drag), A::Draw);
}

#[test]
fn the_print_area_tool_moves_the_frame_from_inside_and_redraws_from_outside() {
    assert_eq!(action(Output, Tool::PrintArea, T::PrintFrame, Drag), A::Move);
    assert_eq!(action(Output, Tool::PrintArea, T::PrintHandle, Drag), A::Reshape);
    assert_eq!(action(Output, Tool::PrintArea, T::Empty, Drag), A::Draw);
    assert_eq!(action(Output, Tool::PrintArea, T::Empty, Click), A::Nothing(PressRefusal::DragToDraw));
    assert_eq!(action(Output, Tool::PrintArea, T::DescriptionTable, Drag), A::Draw);
    assert_eq!(action(Output, Tool::PrintArea, T::PrintFrame, Click), A::Nothing(PressRefusal::DragToEditPrintArea));
    assert_eq!(action(Output, Tool::PrintArea, T::PrintHandle, Click), A::Nothing(PressRefusal::DragToEditPrintArea));
}

#[test]
fn only_the_print_area_tool_sees_the_frame() {
    assert_eq!(action(Output, Tool::Select, T::PrintFrame, Drag), A::Pan);
    assert_eq!(action(Output, Tool::Select, T::PrintHandle, Click), A::Deselect);
    assert_eq!(action(Output, Tool::DescriptionTable, T::PrintFrame, Drag), A::Pan);
}

#[test]
fn the_description_table_tool_drags_the_table_and_ignores_empty_clicks() {
    assert_eq!(action(Output, Tool::DescriptionTable, T::DescriptionTable, Drag), A::Move);
    assert_eq!(action(Output, Tool::DescriptionTable, T::DescriptionTable, Click), A::Nothing(PressRefusal::DragToMoveTable));
    assert_eq!(action(Output, Tool::DescriptionTable, T::Empty, Click), A::Nothing(PressRefusal::DragToMoveTable));
    assert_eq!(action(Output, Tool::DescriptionTable, T::Empty, Drag), A::Pan);
    assert_eq!(action(Output, Tool::Select, T::DescriptionTable, Drag), A::Move);
}

#[test]
fn a_split_tag_opens_the_card_only_for_the_select_tool_and_drags_the_map() {
    assert_eq!(action(Course, Tool::Select, T::SplitTag, Click), A::SelectAndOpenCard);
    assert_eq!(action(Course, Tool::Select, T::SplitTag, Drag), A::Pan);
    assert_eq!(action(Course, Tool::Control, T::SplitTag, Click), A::Place);
    assert_eq!(action(Output, Tool::Select, T::SplitTag, Click), A::OtherStageCard(Course));
}

#[test]
fn window_marks_on_the_map_answer_only_the_select_tool() {
    assert_eq!(action(Output, Tool::Select, T::WindowLine, Click), A::SelectWindow);
    assert_eq!(action(Output, Tool::Select, T::WindowTag, Click), A::SelectWindow);
    assert_eq!(action(Output, Tool::Select, T::WindowLine, Drag), A::Pan);
    assert_eq!(action(Output, Tool::Select, T::WindowTag, Drag), A::Pan);
    assert_eq!(action(Output, Tool::Select, T::WindowCenter, Drag), A::Move);
    assert_eq!(action(Output, Tool::Select, T::WindowEdge, Drag), A::Reshape);
    assert_eq!(action(Output, Tool::PrintArea, T::WindowTag, Click), A::Nothing(PressRefusal::DragToDraw));
    assert_eq!(action(Output, Tool::PrintArea, T::WindowCenter, Drag), A::Draw);
    assert_eq!(action(Output, Tool::DescriptionTable, T::WindowLine, Drag), A::Pan);
    assert_eq!(action(Output, Tool::DescriptionTable, T::WindowTag, Click), A::Nothing(PressRefusal::DragToMoveTable));
}

#[test]
fn an_empty_click_places_with_the_placing_tools_and_deselects_with_select() {
    assert_eq!(action(Course, Tool::Control, T::Empty, Click), A::Place);
    assert_eq!(action(Course, Tool::CoursePoint, T::Empty, Click), A::Place);
    assert_eq!(action(WhiteAndSpecial, Tool::MapPoint, T::Empty, Click), A::Place);
    assert_eq!(action(Map, Tool::Register, T::Empty, Click), A::Place);
    assert_eq!(action(Map, Tool::LatLong, T::Empty, Click), A::Place);
    assert_eq!(action(WhiteAndSpecial, Tool::VertexLine, T::Empty, Click), A::AddVertex);
    assert_eq!(action(Course, Tool::Select, T::Empty, Click), A::Deselect);
    assert_eq!(action(Course, GAP, T::Empty, Click), A::Nothing(PressRefusal::NeedsLeg));
    assert_eq!(action(WhiteAndSpecial, Tool::DragShape, T::Empty, Click), A::Nothing(PressRefusal::DragToDraw));
}

#[test]
fn an_empty_click_with_the_card_open_only_closes_the_card() {
    for tool in [Tool::Select, Tool::Control, Tool::CoursePoint, CURVE] {
        assert_eq!(action_with(Course, tool, T::Empty, Click, card_open()), A::CloseCard, "{tool:?}");
    }
    assert_eq!(action_with(WhiteAndSpecial, Tool::VertexArea, T::Empty, Click, card_open()), A::CloseCard);
    assert_eq!(action_with(Course, Tool::Control, T::Empty, Drag, card_open()), A::Pan);
}

#[test]
fn dragging_from_empty_pans_except_for_drawing_tools_and_shift_select() {
    assert_eq!(action(Course, Tool::Control, T::Empty, Drag), A::Pan);
    assert_eq!(action(Course, Tool::CoursePoint, T::Empty, Drag), A::Pan);
    assert_eq!(action(Course, Tool::Select, T::Empty, Drag), A::Pan);
    assert_eq!(action_with(Course, Tool::Select, T::Empty, Drag, with_modifiers(PressModifiers::SHIFT)), A::Marquee);
    assert_eq!(action_with(Course, Tool::Control, T::Empty, Drag, with_modifiers(PressModifiers::SHIFT)), A::Pan);
    assert_eq!(action(WhiteAndSpecial, Tool::VertexLine, T::Empty, Drag), A::Draw);
    assert_eq!(action(WhiteAndSpecial, Tool::VertexArea, T::Empty, Drag), A::Draw);
    assert_eq!(action(WhiteAndSpecial, Tool::DragShape, T::Empty, Drag), A::Draw);
    assert_eq!(action(WhiteAndSpecial, Tool::MapPoint, T::Empty, Drag), A::Pan);
}

#[test]
fn shift_click_with_select_adds_or_removes_controls_pool_controls_and_special_symbols_only() {
    let shift = with_modifiers(PressModifiers::SHIFT);
    assert_eq!(action_with(Course, Tool::Select, T::Control, Click, shift), A::ToggleInSelection);
    assert_eq!(action_with(Course, Tool::Select, T::PoolControl, Click, shift), A::ToggleInSelection);
    assert_eq!(action_with(WhiteAndSpecial, Tool::Select, T::Special, Click, shift), A::ToggleInSelection);
    assert_eq!(action_with(Course, Tool::Select, T::Number, Click, shift), A::SelectAndOpenCard);
    assert_eq!(action_with(Course, Tool::Select, T::Leg, Click, shift), A::SelectAndOpenCard);
    assert_eq!(action_with(Course, Tool::Control, T::Control, Click, shift), A::SelectAndOpenCard);
    assert_eq!(action_with(WhiteAndSpecial, Tool::Select, T::Control, Click, shift), A::OtherStageCard(Course));
}

#[test]
fn option_drag_on_a_control_or_a_special_symbol_duplicates_it() {
    let option = with_modifiers(PressModifiers::OPTION);
    for tool in [Tool::Select, Tool::Control, Tool::CoursePoint] {
        assert_eq!(action_with(Course, tool, T::Control, Drag, option), A::Duplicate, "{tool:?}");
        assert_eq!(action_with(Course, tool, T::PoolControl, Drag, option), A::Duplicate, "{tool:?}");
    }
    assert_eq!(action_with(WhiteAndSpecial, Tool::Select, T::Special, Drag, option), A::Duplicate);
    assert_eq!(action_with(Course, Tool::Select, T::Number, Drag, option), A::Move);
    assert_eq!(action_with(Course, Tool::Select, T::Handle, Drag, option), A::Reshape);
    assert_eq!(action_with(Course, Tool::Select, T::Control, Click, option), A::SelectAndOpenCard);
    assert_eq!(action_with(WhiteAndSpecial, Tool::Select, T::Control, Drag, option), A::Pan);
}

#[test]
fn symbols_and_numbers_open_the_card_on_click_and_move_on_drag_with_any_tool() {
    for tool in [Tool::Select, Tool::Control, Tool::CoursePoint] {
        assert_eq!(action(Course, tool, T::Control, Click), A::SelectAndOpenCard, "{tool:?}");
        assert_eq!(action(Course, tool, T::Number, Click), A::SelectAndOpenCard, "{tool:?}");
        assert_eq!(action(Course, tool, T::Control, Drag), A::Move, "{tool:?}");
        assert_eq!(action(Course, tool, T::Number, Drag), A::Move, "{tool:?}");
    }
    assert_eq!(action_with(Course, Tool::Control, T::Control, Click, card_open()), A::SelectAndOpenCard);
}

#[test]
fn the_pool_control_joins_the_course_only_with_the_control_tool() {
    assert_eq!(action(Course, Tool::Control, T::PoolControl, Click), A::AddToCourse);
    assert_eq!(action(Course, Tool::Select, T::PoolControl, Click), A::SelectAndOpenCard);
    assert_eq!(action(Course, Tool::CoursePoint, T::PoolControl, Click), A::SelectAndOpenCard);
    assert_eq!(action(Course, Tool::Control, T::PoolControl, Drag), A::Move);
}

#[test]
fn a_dashed_other_branch_becomes_the_representative_only_with_select() {
    assert_eq!(action(Course, Tool::Select, T::OtherBranch, Click), A::ShowBranch);
    assert_eq!(action_with(Course, Tool::Select, T::OtherBranch, Click, card_open()), A::ShowBranch);
    assert_eq!(action(Course, Tool::Select, T::OtherBranch, Drag), A::Pan);
    assert_eq!(action(Course, Tool::Control, T::OtherBranch, Click), A::Place);
    assert_eq!(action(Course, CURVE, T::OtherBranch, Click), A::Nothing(PressRefusal::NeedsLegOrTrace));
    assert_eq!(action(Course, GAP, T::OtherBranch, Click), A::Nothing(PressRefusal::NeedsLeg));
}

#[test]
fn with_all_controls_every_control_is_an_ordinary_symbol() {
    assert_eq!(action_with(Course, Tool::Control, T::PoolControl, Click, all_controls()), A::SelectAndOpenCard);
    assert_eq!(action_with(Course, Tool::Control, T::Control, Click, all_controls()), A::SelectAndOpenCard);
    assert_eq!(action_with(Course, Tool::Control, T::Empty, Click, all_controls()), A::Place);
}

#[test]
fn leg_tools_keep_their_own_behaviour_on_legs() {
    assert_eq!(action(Course, CURVE, T::Leg, Click), A::EditLeg);
    assert_eq!(action_with(Course, CURVE, T::Leg, Click, leg_has_bends()), A::EditLeg);
    assert_eq!(action(Course, GAP, T::Leg, Click), A::EditLeg);
    assert_eq!(action(Course, GAP, T::Leg, Drag), A::Pan);
    assert_eq!(action_with(Course, GAP, T::Leg, Drag, leg_has_bends()), A::Pan);
    assert_eq!(action(Course, MARKED, T::Leg, Click), A::EditLeg);
    assert_eq!(action(Course, CURVE, T::Bend, Drag), A::Reshape);
}

#[test]
fn the_gap_and_mark_tools_treat_a_stray_plus_as_the_leg_it_sits_on() {
    assert_eq!(action(Course, MARKED, T::LegPlus, Click), A::EditLeg);
    assert_eq!(action(Course, GAP, T::LegPlus, Click), A::EditLeg);
    assert_eq!(action(Course, GAP, T::LegPlus, Drag), A::Pan);
}

#[test]
fn the_curve_tool_bends_a_leg_with_bends_at_the_grabbed_place_and_curves_a_straight_one() {
    assert_eq!(action_with(Course, CURVE, T::Leg, Drag, leg_has_bends()), A::AddBend);
    assert_eq!(action(Course, CURVE, T::Leg, Drag), A::EditLeg);
}

#[test]
fn the_curve_tool_treats_a_circle_outside_the_course_as_an_empty_place() {
    for modifiers in [PressModifiers::NONE, PressModifiers::OPTION] {
        assert_eq!(
            action_with(Course, CURVE, T::PoolControl, Drag, with_modifiers(modifiers)),
            action_with(Course, CURVE, T::Empty, Drag, with_modifiers(modifiers)),
            "{modifiers:?}"
        );
    }
    assert_eq!(action(Course, CURVE, T::PoolControl, Drag), A::Pan);
    assert_eq!(action(Course, CURVE, T::PoolControl, Click), A::Nothing(PressRefusal::NeedsLegOrTrace));
}

#[test]
fn the_curve_tool_traces_from_a_control_and_duplicates_with_option() {
    assert_eq!(action(Course, CURVE, T::Control, Drag), A::Trace);
    assert_eq!(action_with(Course, CURVE, T::PoolControl, Drag, all_controls()), A::Trace);
    assert_eq!(action(Course, CURVE, T::Control, Click), A::SelectAndOpenCard);
    assert_eq!(action_with(Course, CURVE, T::Control, Drag, with_modifiers(PressModifiers::OPTION)), A::Duplicate);
    assert_eq!(action(Course, CURVE, T::Number, Drag), A::Move);
    assert_eq!(action(Course, Tool::Select, T::Control, Drag), A::Move);
    assert_eq!(action(Course, GAP, T::Control, Drag), A::Move);
}

#[test]
fn the_end_of_a_kept_trace_continues_only_with_the_curve_tool() {
    assert_eq!(action(Course, CURVE, T::TraceEnd, Drag), A::ContinueTrace);
    assert_eq!(action(Course, CURVE, T::TraceEnd, Click), A::Nothing(PressRefusal::DragToContinueTrace));
    assert_eq!(action(Course, Tool::Select, T::TraceEnd, Click), A::Deselect);
    assert_eq!(action(Course, Tool::Select, T::TraceEnd, Drag), A::Pan);
}

#[test]
fn the_curve_tool_asks_for_a_leg_or_a_trace_on_an_empty_click() {
    assert_eq!(action(Course, CURVE, T::Empty, Click), A::Nothing(PressRefusal::NeedsLegOrTrace));
    assert_eq!(action(Course, CURVE, T::Special, Click), A::Nothing(PressRefusal::NeedsLegOrTrace));
    assert_eq!(action(Course, MARKED, T::Empty, Click), A::Nothing(PressRefusal::NeedsLeg));
    assert_eq!(action_with(Course, CURVE, T::Empty, Click, card_open()), A::CloseCard);
}

#[test]
fn other_stage_two_tools_select_the_leg_and_open_its_card() {
    assert_eq!(action(Course, Tool::Select, T::Leg, Click), A::SelectAndOpenCard);
    assert_eq!(action(Course, Tool::Control, T::Leg, Click), A::SelectAndOpenCard);
    assert_eq!(action(Course, Tool::Select, T::Leg, Drag), A::Pan);
}

#[test]
fn only_the_plus_of_the_chosen_leg_adds_a_bend() {
    assert_eq!(action(Course, Tool::Select, T::LegPlus, Drag), A::AddBend);
    assert_eq!(action(Course, Tool::Control, T::LegPlus, Drag), A::AddBend);
    assert_eq!(action(Course, CURVE, T::LegPlus, Drag), A::AddBend);
    assert_eq!(action(Course, Tool::Select, T::LegPlus, Click), A::InsertBend);
    assert_eq!(action(Course, CURVE, T::LegPlus, Click), A::InsertBend);
    assert_eq!(action(Course, Tool::Select, T::Bend, Drag), A::Reshape);
    assert_eq!(action(Course, Tool::Select, T::Handle, Drag), A::Reshape);
    assert_eq!(action(Course, Tool::Select, T::Bend, Click), A::Select);
}

#[test]
fn in_stage_three_selecting_a_leg_opens_the_section_card() {
    assert_eq!(action(WhiteAndSpecial, Tool::Select, T::Leg, Click), A::SectionCard(SectionCardButton::AddSection));
    assert_eq!(
        action_with(
            WhiteAndSpecial,
            Tool::Select,
            T::Leg,
            Click,
            Flags { section_selected: true, leg_touches_section: true, ..Flags::default() }
        ),
        A::SectionCard(SectionCardButton::ExtendSection)
    );
    assert_eq!(
        action_with(WhiteAndSpecial, Tool::Select, T::Leg, Click, Flags { section_selected: true, ..Flags::default() }),
        A::SectionCard(SectionCardButton::AddSection)
    );
    assert_eq!(action(WhiteAndSpecial, Tool::Select, T::Leg, Drag), A::Pan);
    assert_eq!(action_with(WhiteAndSpecial, Tool::Select, T::Leg, Drag, leg_has_bends()), A::Pan);
}

fn section_button(selected: bool, touches: bool, inside: bool, off_main_line: bool) -> PressAction {
    action_with(
        WhiteAndSpecial,
        Tool::Select,
        T::Leg,
        Click,
        Flags {
            section_selected: selected,
            leg_touches_section: touches,
            leg_inside_section: inside,
            leg_off_main_line: off_main_line,
            ..Flags::default()
        },
    )
}

#[test]
fn the_section_card_button_follows_the_selected_section_the_sections_around_the_leg_and_forks() {
    use SectionCardAction::{Add, Extend};
    use SectionCardButton::{AddSection, ExtendSection, Unavailable};
    use SectionCardRefusal::{InsideSection, OffMainLine};
    let rows = [
        (false, false, false, false, AddSection),
        (false, false, true, false, Unavailable(Add, InsideSection)),
        (true, false, false, false, AddSection),
        (true, false, true, false, Unavailable(Add, InsideSection)),
        (true, true, false, false, ExtendSection),
        (true, true, true, false, ExtendSection),
        (false, false, false, true, Unavailable(Add, OffMainLine)),
        (false, false, true, true, Unavailable(Add, OffMainLine)),
        (true, true, false, true, Unavailable(Extend, OffMainLine)),
    ];
    for (selected, touches, inside, off_main_line, button) in rows {
        assert_eq!(
            section_button(selected, touches, inside, off_main_line),
            A::SectionCard(button),
            "{selected} {touches} {inside} {off_main_line}"
        );
    }
    assert_eq!(Unavailable(Extend, OffMainLine).action(), Extend);
    assert_eq!(Unavailable(Add, InsideSection).refusal(), Some(InsideSection));
    assert_eq!(ExtendSection.refusal(), None);
}

#[test]
fn the_section_card_button_covers_all_sixteen_combinations_of_its_four_flags() {
    use SectionCardAction::{Add, Extend};
    use SectionCardButton::{AddSection, ExtendSection, Unavailable};
    use SectionCardRefusal::{InsideSection, OffMainLine};
    let rows = [
        (false, false, false, false, AddSection),
        (false, false, false, true, Unavailable(Add, OffMainLine)),
        (false, false, true, false, Unavailable(Add, InsideSection)),
        (false, false, true, true, Unavailable(Add, OffMainLine)),
        (false, true, false, false, AddSection),
        (false, true, false, true, Unavailable(Add, OffMainLine)),
        (false, true, true, false, Unavailable(Add, InsideSection)),
        (false, true, true, true, Unavailable(Add, OffMainLine)),
        (true, false, false, false, AddSection),
        (true, false, false, true, Unavailable(Add, OffMainLine)),
        (true, false, true, false, Unavailable(Add, InsideSection)),
        (true, false, true, true, Unavailable(Add, OffMainLine)),
        (true, true, false, false, ExtendSection),
        (true, true, false, true, Unavailable(Extend, OffMainLine)),
        (true, true, true, false, ExtendSection),
        (true, true, true, true, Unavailable(Extend, OffMainLine)),
    ];
    assert_eq!(rows.len(), 16);
    for (selected, touches, inside, off_main_line, button) in rows {
        assert_eq!(
            section_button(selected, touches, inside, off_main_line),
            A::SectionCard(button),
            "{selected} {touches} {inside} {off_main_line}"
        );
    }
}

#[test]
fn in_stage_three_the_selected_legs_bends_handles_and_pluses_bend_the_leg() {
    assert_eq!(action(WhiteAndSpecial, Tool::Select, T::Bend, Click), A::Select);
    assert_eq!(action(WhiteAndSpecial, Tool::Select, T::Handle, Click), A::Select);
    assert_eq!(action(WhiteAndSpecial, Tool::Select, T::Bend, Drag), A::Reshape);
    assert_eq!(action(WhiteAndSpecial, Tool::Select, T::Handle, Drag), A::Reshape);
    assert_eq!(action(WhiteAndSpecial, Tool::Select, T::LegPlus, Click), A::InsertBend);
    assert_eq!(action(WhiteAndSpecial, Tool::Select, T::LegPlus, Drag), A::AddBend);
    assert_eq!(action_with(WhiteAndSpecial, Tool::Select, T::Bend, Click, card_open()), A::Select);
    assert_eq!(action(WhiteAndSpecial, Tool::MapPoint, T::Bend, Click), A::Place);
    assert_eq!(action(WhiteAndSpecial, Tool::VertexLine, T::LegPlus, Drag), A::Draw);
    assert_eq!(SectionCardButton::AddSection.refusal(), None);
}

#[test]
fn other_stage_objects_offer_a_move_to_their_stage_with_select() {
    assert_eq!(action(WhiteAndSpecial, Tool::Select, T::Control, Click), A::OtherStageCard(Course));
    assert_eq!(action(WhiteAndSpecial, Tool::Select, T::Number, Click), A::OtherStageCard(Course));
    assert_eq!(action(Course, Tool::Select, T::Special, Click), A::OtherStageCard(WhiteAndSpecial));
    assert_eq!(action(Course, Tool::Select, T::CustomObject, Click), A::OtherStageCard(WhiteAndSpecial));
    assert_eq!(action(Map, Tool::Select, T::Control, Click), A::OtherStageCard(Course));
    assert_eq!(action(Output, Tool::Select, T::Special, Click), A::OtherStageCard(WhiteAndSpecial));
    assert_eq!(action(Course, Tool::Select, T::DescriptionTable, Click), A::OtherStageCard(Output));
    assert_eq!(action(WhiteAndSpecial, Tool::Select, T::Control, Drag), A::Pan);
}

#[test]
fn placing_tools_do_not_hit_other_stage_objects() {
    assert_eq!(action(Course, Tool::Control, T::Special, Click), A::Place);
    assert_eq!(action(Course, Tool::Control, T::CustomObject, Drag), A::Pan);
    assert_eq!(action(Course, GAP, T::Special, Click), A::Nothing(PressRefusal::NeedsLeg));
    assert_eq!(action(Map, Tool::Register, T::Control, Click), A::Place);
}

#[test]
fn custom_objects_move_and_reshape_in_stage_three() {
    assert_eq!(action(WhiteAndSpecial, Tool::Select, T::CustomObject, Drag), A::Move);
    assert_eq!(action(WhiteAndSpecial, Tool::Select, T::CustomObject, Click), A::SelectAndOpenCard);
    assert_eq!(action(WhiteAndSpecial, Tool::Select, T::CustomVertex, Drag), A::Reshape);
    assert_eq!(action(WhiteAndSpecial, Tool::MapPoint, T::CustomVertex, Drag), A::Move);
    assert_eq!(action(WhiteAndSpecial, Tool::Select, T::Special, Drag), A::Move);
    assert_eq!(action(WhiteAndSpecial, Tool::MapPoint, T::Special, Click), A::SelectAndOpenCard);
}

#[test]
fn mask_edit_regions_have_no_map_selection_and_count_as_empty() {
    assert_eq!(action(WhiteAndSpecial, Tool::Select, T::MaskEditRegion, Click), A::Deselect);
    assert_eq!(action(WhiteAndSpecial, Tool::DragShape, T::MaskEditRegion, Drag), A::Draw);
}

#[test]
fn space_pans_on_drag_and_does_nothing_on_click() {
    let space = with_modifiers(PressModifiers::SPACE);
    assert_eq!(action_with(Course, Tool::Control, T::Control, Drag, space), A::Pan);
    assert_eq!(
        action_with(WhiteAndSpecial, Tool::VertexArea, T::Empty, Drag, Flags { drawing: true, ..space }),
        A::Pan
    );
    assert_eq!(action_with(Course, Tool::Control, T::Empty, Click, space), A::Nothing(PressRefusal::SpaceHeld));
}

#[test]
fn every_tool_belongs_to_one_stage_except_select() {
    assert_eq!(Tool::Select.stage(), None);
    for tool in Tool::ALL.into_iter().filter(|tool| *tool != Tool::Select) {
        assert_eq!(Stage::ALL.into_iter().filter(|stage| tool.belongs_to(*stage)).count(), 1, "{tool:?}");
    }
}

#[test]
fn every_list_of_values_names_each_value_once_in_order() {
    assert!(Stage::ALL.iter().enumerate().all(|(index, value)| value.ordinal() == index));
    assert!(Tool::ALL.iter().enumerate().all(|(index, value)| value.ordinal() == index));
    assert!(T::ALL.iter().enumerate().all(|(index, value)| value.ordinal() == index));
    assert!(PressGesture::ALL.iter().enumerate().all(|(index, value)| value.ordinal() == index));
    assert_eq!(Tool::ALL.iter().filter(|tool| matches!(tool, Tool::Leg(_))).count(), LegTool::ALL.len());
    assert_eq!(PressModifiers::all_combinations().len(), 8);
}

fn flags(bits: u32, modifiers: PressModifiers) -> Flags {
    Flags {
        modifiers,
        card_open: bits & 1 != 0,
        drawing: bits & 2 != 0,
        all_controls: bits & 4 != 0,
        section_selected: bits & 8 != 0,
        leg_touches_section: bits & 16 != 0,
        leg_has_bends: bits & 32 != 0,
        leg_inside_section: bits & 64 != 0,
        leg_off_main_line: bits & 128 != 0,
    }
}

#[test]
fn every_combination_gives_exactly_one_sensible_action() {
    let mut count = 0;
    for stage in Stage::ALL {
        for tool in Tool::ALL.into_iter().filter(|tool| tool.belongs_to(stage)) {
            for target in T::ALL {
                for gesture in PressGesture::ALL {
                    for modifiers in PressModifiers::all_combinations() {
                        for bits in 0..256 {
                            let press = press(stage, tool, target, gesture, flags(bits, modifiers));
                            check(&press, press.action());
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(count > 50_000);
}

#[test]
fn every_combination_with_the_section_flags_gives_an_action() {
    let mut count = 0;
    for stage in Stage::ALL {
        for tool in Tool::ALL {
            for target in T::ALL {
                for gesture in PressGesture::ALL {
                    for modifiers in PressModifiers::all_combinations() {
                        for bits in 0..256 {
                            let press = press(stage, tool, target, gesture, flags(bits, modifiers));
                            let action = press.action();
                            if tool.belongs_to(stage) {
                                check(&press, action);
                            }
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(count, Stage::ALL.len() * Tool::ALL.len() * T::ALL.len() * PressGesture::ALL.len() * 8 * 256);
}

fn check(press: &Press, action: PressAction) {
    let context = format!("{press:?} → {action:?}");
    match press.gesture {
        Click => {
            assert!(
                ![A::Pan, A::Move, A::Reshape, A::Draw, A::Marquee, A::AddBend, A::Duplicate, A::Trace, A::ContinueTrace].contains(&action),
                "{context}"
            );
        }
        Drag => {
            assert!(
                ![
                    A::Place,
                    A::AddToCourse,
                    A::AddVertex,
                    A::SelectAndOpenCard,
                    A::Select,
                    A::CloseCard,
                    A::Deselect,
                    A::FinishDrawing,
                    A::CloseDrawing,
                    A::ToggleInSelection,
                    A::SelectWindow,
                    A::InsertBend
                ]
                .contains(&action),
                "{context}"
            );
            assert!(!matches!(action, A::OtherStageCard(_)), "{context}");
            assert!(!matches!(action, A::SectionCard(_)), "{context}");
        }
    }
    if let A::OtherStageCard(stage) = action {
        assert_ne!(stage, press.stage, "{context}");
        assert_eq!(press.tool, Tool::Select, "{context}");
    }
    if matches!(action, A::SectionCard(_)) {
        assert_eq!(press.stage, WhiteAndSpecial, "{context}");
    }
    if [A::Place, A::AddToCourse].contains(&action) {
        assert!(!(press.tool == Tool::Select || press.tool.draws_by_dragging()), "{context}");
    }
    if action == A::AddToCourse {
        assert!(!press.all_controls, "{context}");
    }
    if [A::AddVertex, A::FinishDrawing, A::CloseDrawing].contains(&action) {
        assert!(press.tool.draws_by_vertex(), "{context}");
    }
    if action == A::Marquee {
        assert!(press.modifiers.contains(PressModifiers::SHIFT), "{context}");
    }
    if action == A::ToggleInSelection {
        assert!(press.modifiers.contains(PressModifiers::SHIFT) && press.tool == Tool::Select, "{context}");
    }
    if action == A::Duplicate {
        assert!(press.modifiers.contains(PressModifiers::OPTION), "{context}");
    }
    if [A::InsertBend, A::AddBend].contains(&action) {
        assert!(press.stage == Course || press.stage == WhiteAndSpecial && press.tool == Tool::Select, "{context}");
    }
    if [A::Trace, A::ContinueTrace].contains(&action) {
        assert!(press.tool == CURVE && press.stage == Course, "{context}");
    }
    if press.modifiers.contains(PressModifiers::SPACE) {
        assert!(action == A::Pan || action == A::Nothing(PressRefusal::SpaceHeld), "{context}");
    }
    if press.drawing && press.tool.draws_by_vertex() && !press.modifiers.contains(PressModifiers::SPACE) {
        assert!([A::AddVertex, A::FinishDrawing, A::CloseDrawing, A::Draw].contains(&action), "{context}");
    }
    if press.card_open
        && press.gesture == Click
        && press.target == T::Empty
        && !press.drawing
        && !press.modifiers.contains(PressModifiers::SPACE)
    {
        assert_eq!(action, A::CloseCard, "{context}");
    }
}

#[test]
fn the_rules_file_stands_alone_for_the_i_pad_screen() {
    let source = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/press_rules.rs")).unwrap();
    let imports: Vec<&str> = source.lines().filter(|line| line.starts_with("use ") || line.starts_with("pub use ")).collect();
    assert!(imports.is_empty(), "{imports:?}");
    let words: Vec<&str> = source.split(|c: char| !(c.is_alphanumeric() || c == '_')).collect();
    for name in ["omstr_model", "omstr_path", "web_sys", "wasm_bindgen", "DocumentModel", "Tool", "CourseView", "Selection", "Event"] {
        assert!(!words.contains(&name), "{name}");
    }
}

#[test]
fn every_refusal_reason_and_stage_title_reads_as_in_the_swift_version() {
    let reasons: Vec<&str> = PressRefusal::ALL.iter().map(|refusal| refusal.reason()).collect();
    assert_eq!(
        reasons,
        [
            "レッグを押してください",
            "レッグを押すか、コントロールから引いてなぞってください",
            "ドラッグして描きます",
            "定義表は引いて動かします",
            "枠の辺や丸いつまみを引くと大きさが、枠の中を引くと位置が変わります",
            "続けて引くか、Esc でやめます（コントロールを動かすときは「選ぶ」で引きます）",
            "Space を押している間は地図を動かします",
        ]
    );
    let titles: Vec<String> = Stage::ALL.iter().map(|stage| stage.numbered_title()).collect();
    assert_eq!(titles, ["1 地図", "2 コース", "3 白と特設", "4 出力"]);
    assert!(Stage::Map < Stage::Output);
}
