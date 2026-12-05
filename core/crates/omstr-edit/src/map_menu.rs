use omstr_model::event::{ControlID, ControlKind, CourseControlID, CourseElement, CourseID, Event, LengthMeasure};
use omstr_model::forking::ForkID;
use omstr_model::primitives::MapPoint;

use crate::finish_conversion::finish_refusal;
use crate::fork_editing::{elements_in, location_of, owner_of_branch, visit_id, BranchOwner, ElementContainer};
use crate::leg_handles::is_smooth_bend;
use crate::split_editing::{fork_refusal, split_toggle, SplitToggle};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum MapMenuSubject {
    CourseControl(CourseControlID),
    PoolControl(ControlID),
    Leg { from: ControlID, to: ControlID },
    Bend { from: ControlID, to: ControlID, index: usize },
}

#[derive(Clone, Debug, PartialEq)]
pub enum MapMenuCommand {
    AddBranch(ForkID),
    ForkAfter,
    MakeLoop,
    Duplicate,
    AddToSelection,
    RemoveFromCourse,
    MakeFinish,
    ToggleSplit,
    AddToCourse,
    DeleteControl(ControlID),
    LengthMeasure(LengthMeasure),
    ToggleMarkedRoute,
    Straighten,
    ClearGaps,
    Corner,
    Smooth,
    RemoveBend,
    AddBendHere(MapPoint),
}

#[derive(Clone, Debug, PartialEq)]
pub struct MapMenuItem {
    pub title: String,
    pub command: MapMenuCommand,
    pub keys: Option<String>,
    pub is_enabled: bool,
    pub is_checked: bool,
    pub is_destructive: bool,
    pub help: Option<String>,
}

impl MapMenuItem {
    pub fn new(title: impl Into<String>, command: MapMenuCommand) -> MapMenuItem {
        MapMenuItem { title: title.into(), command, keys: None, is_enabled: true, is_checked: false, is_destructive: false, help: None }
    }

    fn keys(mut self, keys: &str) -> MapMenuItem {
        self.keys = Some(keys.to_string());
        self
    }

    fn enabled(mut self, is_enabled: bool) -> MapMenuItem {
        self.is_enabled = is_enabled;
        self
    }

    fn checked(mut self, is_checked: bool) -> MapMenuItem {
        self.is_checked = is_checked;
        self
    }

    fn destructive(mut self) -> MapMenuItem {
        self.is_destructive = true;
        self
    }

    fn help(mut self, help: Option<String>) -> MapMenuItem {
        self.help = help;
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MapMenuEntry {
    Item(MapMenuItem),
    Submenu(String, Vec<MapMenuItem>),
    Separator,
}

impl MapMenuEntry {
    pub fn items(&self) -> Vec<&MapMenuItem> {
        match self {
            MapMenuEntry::Item(item) => vec![item],
            MapMenuEntry::Submenu(_, items) => items.iter().collect(),
            MapMenuEntry::Separator => Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapMenuState {
    pub course: Option<CourseID>,
    pub is_in_selection: bool,
    pub point: Option<MapPoint>,
    pub bends_only: bool,
}

impl MapMenuState {
    pub fn new(course: Option<CourseID>) -> MapMenuState {
        MapMenuState { course, ..MapMenuState::default() }
    }
}

pub fn map_menu(event: &Event, subject: &MapMenuSubject, state: &MapMenuState) -> Vec<MapMenuEntry> {
    match subject {
        MapMenuSubject::CourseControl(id) => course_control_menu(event, id, state),
        MapMenuSubject::PoolControl(id) => pool_control_menu(id, state),
        MapMenuSubject::Leg { from, to } => leg_menu(event, from, to, state),
        MapMenuSubject::Bend { from, to, index } => bend_menu(event, from, to, *index, state),
    }
}

fn course_control_menu(event: &Event, id: &CourseControlID, state: &MapMenuState) -> Vec<MapMenuEntry> {
    let Some(course) = state.course.as_ref().and_then(|course| event.course(course)) else { return Vec::new() };
    let Some(location) = location_of(event, id, &course.id) else { return Vec::new() };
    let visit = visit_id(id);
    let element = elements_in(event, &location.container).and_then(|elements| elements.get(location.index));
    let control_id = match element {
        Some(CourseElement::Control(placed)) => Some(placed.control_id.clone()),
        Some(CourseElement::Loop(found)) => Some(found.center.control_id.clone()),
        Some(CourseElement::Fork(_)) | None => None,
    };
    let kind = control_id.as_ref().and_then(|control| event.control(control)).map(|control| control.kind);
    let refusal = finish_refusal(event, &visit, course);
    let mut entries = Vec::new();
    if let ElementContainer::Branch(branch) = &location.container {
        if let Some(BranchOwner::Fork(owner)) = owner_of_branch(event, branch) {
            entries.push(MapMenuEntry::Item(MapMenuItem::new(format!("分岐 {} に枝を足す", event.fork_label(&owner)), MapMenuCommand::AddBranch(owner))));
        }
    }
    let fork_refused = fork_refusal(event, &location.container);
    let can_loop = match element {
        Some(CourseElement::Control(_)) => kind != Some(ControlKind::Start) && kind != Some(ControlKind::Finish),
        Some(CourseElement::Loop(_)) | Some(CourseElement::Fork(_)) | None => false,
    };
    entries.push(MapMenuEntry::Item(
        MapMenuItem::new("後に新しい分岐", MapMenuCommand::ForkAfter)
            .enabled(fork_refused.is_none())
            .help(fork_refused.map(|refusal| refusal.reason().to_string())),
    ));
    let loop_help = fork_refused
        .map(|refusal| refusal.reason().to_string())
        .or_else(|| (!can_loop).then(|| "周回の中心にできるのは、まだ周回の中心でないコントロールだけです".to_string()));
    entries.push(MapMenuEntry::Item(
        MapMenuItem::new("周回をつくる…", MapMenuCommand::MakeLoop).enabled(can_loop && fork_refused.is_none()).help(loop_help),
    ));
    entries.extend([
        MapMenuEntry::Separator,
        MapMenuEntry::Item(MapMenuItem::new("複製", MapMenuCommand::Duplicate)),
        MapMenuEntry::Item(MapMenuItem::new(if state.is_in_selection { "選択から外す" } else { "選択に足す" }, MapMenuCommand::AddToSelection)),
        MapMenuEntry::Item(MapMenuItem::new("このコースから外す", MapMenuCommand::RemoveFromCourse).keys("⌫")),
    ]);
    let split = MapMenuItem::new("ここでコースを分ける", MapMenuCommand::ToggleSplit);
    match split_toggle(event, &visit, course) {
        SplitToggle::Hidden => {}
        SplitToggle::Off => entries.push(MapMenuEntry::Item(split)),
        SplitToggle::On => entries.push(MapMenuEntry::Item(split.checked(true))),
        SplitToggle::Refused(reason) => entries.push(MapMenuEntry::Item(split.enabled(false).help(Some(reason.reason().to_string())))),
    }
    entries.push(MapMenuEntry::Item(
        MapMenuItem::new("ゴールにする", MapMenuCommand::MakeFinish).enabled(refusal.is_none()).help(refusal.map(|refusal| refusal.reason())),
    ));
    if let Some(control_id) = control_id {
        entries.push(MapMenuEntry::Item(MapMenuItem::new("コントロールを消す…", MapMenuCommand::DeleteControl(control_id)).destructive()));
    }
    entries
}

fn pool_control_menu(id: &ControlID, state: &MapMenuState) -> Vec<MapMenuEntry> {
    vec![
        MapMenuEntry::Item(MapMenuItem::new("このコースに入れる", MapMenuCommand::AddToCourse).enabled(state.course.is_some())),
        MapMenuEntry::Separator,
        MapMenuEntry::Item(MapMenuItem::new("コントロールを消す…", MapMenuCommand::DeleteControl(id.clone())).destructive()),
    ]
}

fn leg_menu(event: &Event, from: &ControlID, to: &ControlID, state: &MapMenuState) -> Vec<MapMenuEntry> {
    let add_bend: Vec<MapMenuEntry> =
        state.point.map(|point| MapMenuEntry::Item(MapMenuItem::new("ここに曲げ点を足す", MapMenuCommand::AddBendHere(point)))).into_iter().collect();
    if state.bends_only {
        return add_bend;
    }
    let leg = state.course.as_ref().and_then(|course| event.leg(from, to, course));
    let measure = leg.map_or(LengthMeasure::Straight, |leg| leg.length_measure);
    let mut entries = add_bend;
    if !entries.is_empty() {
        entries.push(MapMenuEntry::Separator);
    }
    entries.extend([
        MapMenuEntry::Submenu(
            "測り方".to_string(),
            vec![
                MapMenuItem::new("直線", MapMenuCommand::LengthMeasure(LengthMeasure::Straight)).checked(measure == LengthMeasure::Straight),
                MapMenuItem::new("線に沿う", MapMenuCommand::LengthMeasure(LengthMeasure::AlongPath)).checked(measure == LengthMeasure::AlongPath),
            ],
        ),
        MapMenuEntry::Item(MapMenuItem::new("マークトルート", MapMenuCommand::ToggleMarkedRoute).checked(leg.is_some_and(|leg| leg.marked_route.is_some()))),
        MapMenuEntry::Separator,
        MapMenuEntry::Item(MapMenuItem::new("直線に戻す", MapMenuCommand::Straighten).enabled(leg.is_some_and(|leg| !leg.shape.is_empty()))),
        MapMenuEntry::Item(MapMenuItem::new("切れ目を消す", MapMenuCommand::ClearGaps).enabled(leg.is_some_and(|leg| !leg.gaps.is_empty()))),
    ]);
    entries
}

fn bend_menu(event: &Event, from: &ControlID, to: &ControlID, index: usize, state: &MapMenuState) -> Vec<MapMenuEntry> {
    let smooth = state.course.as_ref().is_some_and(|course| is_smooth_bend(event, from, to, course, index));
    vec![
        MapMenuEntry::Item(MapMenuItem::new("角", MapMenuCommand::Corner).checked(!smooth)),
        MapMenuEntry::Item(MapMenuItem::new("なめらか", MapMenuCommand::Smooth).checked(smooth)),
        MapMenuEntry::Separator,
        MapMenuEntry::Item(MapMenuItem::new("消す", MapMenuCommand::RemoveBend).keys("⌫")),
    ]
}
