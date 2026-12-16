use std::collections::HashSet;

use omstr_model::event::{
    Control, ControlID, ControlKind, Correspondence, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, SpecialSymbol,
    SpecialSymbolID, Underlay, UnderlayID,
};
use omstr_model::forking::{removing_controls, updating_controls, ForkingError};
use omstr_model::primitives::{AffineTransform2D, EntityID, MapPoint, MapRect};
use omstr_model::symbology::{CourseSymbolCatalog, CourseSymbolID};
use omstr_model::paper_frame::PaperFrame;
use omstr_path::registration::{similarity, PointCorrespondence, RegistrationFit};
use omstr_path::Point;

use crate::control_code::CodeRefusal;
use crate::custom_editing::CustomEditError;
use crate::fork_editing::ForkEditError;
use crate::leg_handles::carry_handles;
use crate::mask_editing::keep_mask_sections_on_course;
use crate::split_editing::{keep_splits, SplitRefusal};

#[derive(Clone, Debug, PartialEq)]
pub enum EditError {
    NoSuchCourse,
    NoSuchControl,
    NoSuchUnderlay,
    NoSuchBend,
    UnsupportedPrintScale(i64),
    NotEnoughCorrespondences,
    NoSuchCourseControl,
    NoSuchClass,
    EmptyClassName,
    DuplicateClassName(String),
    NoSuchTeam,
    NoSuchCompetitor,
    Fork(ForkEditError),
    Split(SplitRefusal),
    Forking(ForkingError),
    InvalidCellSize(f64),
    RefusedCode(CodeRefusal),
    Custom(CustomEditError),
    Assignment(Vec<String>),
    SymbolSizePercentOutOfRange(i64),
}

impl From<CustomEditError> for EditError {
    fn from(error: CustomEditError) -> Self {
        EditError::Custom(error)
    }
}

impl From<ForkEditError> for EditError {
    fn from(error: ForkEditError) -> Self {
        EditError::Fork(error)
    }
}

impl From<SplitRefusal> for EditError {
    fn from(refusal: SplitRefusal) -> Self {
        EditError::Split(refusal)
    }
}

pub(crate) fn new_id<Tag>(random_bytes: &mut impl FnMut() -> [u8; 16]) -> EntityID<Tag> {
    EntityID::from_random_bytes(random_bytes())
}

pub fn next_code(event: &Event, kind: ControlKind) -> String {
    let used: HashSet<&str> = event.controls.iter().map(|control| control.code.as_str()).collect();
    match kind {
        ControlKind::Control => (31..).map(|code: i64| code.to_string()).find(|code| !used.contains(code.as_str())).unwrap_or_default(),
        ControlKind::Start => first_free("S", &used),
        ControlKind::Finish => first_free("F", &used),
        ControlKind::MapExchange => first_free("M", &used),
        ControlKind::MapIssue => first_free("I", &used),
    }
}

fn first_free(prefix: &str, used: &HashSet<&str>) -> String {
    (1..).map(|number: i64| format!("{prefix}{number}")).find(|code| !used.contains(code.as_str())).unwrap_or_default()
}

pub fn add_control(
    event: &mut Event,
    kind: ControlKind,
    position: MapPoint,
    code: Option<&str>,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> ControlID {
    let code = code.map(str::to_string).unwrap_or_else(|| next_code(event, kind));
    let control = Control::new(new_id(random_bytes), code, kind, position);
    let id = control.id.clone();
    event.controls.push(control);
    id
}

pub fn insert_into(
    event: &mut Event,
    control: &ControlID,
    course: &CourseID,
    index: Option<usize>,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> Result<CourseControlID, EditError> {
    if event.control(control).is_none() {
        return Err(EditError::NoSuchControl);
    }
    let placed = CourseControl::new(new_id(random_bytes), control.clone());
    let id = placed.id.clone();
    update_course(event, course, |course| {
        let at = index.unwrap_or(course.elements.len()).min(course.elements.len());
        course.elements.insert(at, CourseElement::Control(placed));
        Ok(())
    })?;
    Ok(id)
}

pub fn move_control(event: &mut Event, id: &ControlID, position: MapPoint) -> Result<(), EditError> {
    let index = event.controls.iter().position(|control| &control.id == id).ok_or(EditError::NoSuchControl)?;
    let delta = position - event.controls[index].position;
    carry_handles(event, id, delta);
    event.controls[index].position = position;
    Ok(())
}

pub fn remove_from_course(event: &mut Event, course_control: &CourseControlID, course: &CourseID) -> Result<(), EditError> {
    update_course(event, course, |course| {
        course.elements = removing_controls(&course.elements, &mut |control| &control.id == course_control);
        Ok(())
    })
}

pub fn delete_control(event: &mut Event, id: &ControlID) {
    event.controls.retain(|control| &control.id != id);
    for index in 0..event.courses.len() {
        let course = &mut event.courses[index];
        course.legs.retain(|leg| &leg.from != id && &leg.to != id);
        let previous = course.elements.clone();
        course.elements = removing_controls(&previous, &mut |control| &control.control_id == id);
        keep_mask_sections_on_course(course, &previous);
        keep_splits(event, index, &previous);
    }
    event.remove_control_from_forks(id);
}

pub fn set_number_offset(
    event: &mut Event,
    course_control: &CourseControlID,
    course: &CourseID,
    offset: Option<MapPoint>,
) -> Result<(), EditError> {
    update_course(event, course, |course| {
        course.elements = updating_controls(&course.elements, &mut |control| {
            if &control.id == course_control {
                control.number_offset = offset;
            }
        });
        Ok(())
    })?;
    event.update_fork_controls(&mut |control| {
        if &control.id == course_control {
            control.number_offset = offset;
        }
    });
    Ok(())
}

pub fn update_course(
    event: &mut Event,
    id: &CourseID,
    body: impl FnOnce(&mut Course) -> Result<(), EditError>,
) -> Result<(), EditError> {
    let index = event.courses.iter().position(|course| &course.id == id).ok_or(EditError::NoSuchCourse)?;
    let previous = event.courses[index].elements.clone();
    body(&mut event.courses[index])?;
    keep_mask_sections_on_course(&mut event.courses[index], &previous);
    keep_splits(event, index, &previous);
    Ok(())
}

pub fn add_course(event: &mut Event, name: &str, print_scale: i64, random_bytes: &mut impl FnMut() -> [u8; 16]) -> CourseID {
    let course = Course::new(new_id(random_bytes), name, print_scale);
    let id = course.id.clone();
    event.courses.push(course);
    id
}

pub fn delete_course(event: &mut Event, id: &CourseID) -> usize {
    event.courses.retain(|course| &course.id != id);
    for class in &mut event.classes {
        if class.course_id.as_ref() == Some(id) {
            class.course_id = None;
        }
    }
    for symbol in &mut event.special_symbols {
        if let Some(courses) = &mut symbol.courses {
            courses.retain(|course| course != id);
        }
    }
    let windows = event.sheets.iter().map(|sheet| sheet.windows.iter().filter(|window| &window.course == id).count()).sum();
    for sheet in &mut event.sheets {
        sheet.windows.retain(|window| &window.course != id);
    }
    windows
}

pub fn set_print_scale(event: &mut Event, scale: i64, course: &CourseID) -> Result<(), EditError> {
    if !CourseSymbolCatalog::isom2017_2().supported_print_scales().contains(&scale) {
        return Err(EditError::UnsupportedPrintScale(scale));
    }
    let map_scale = event.map_scale;
    update_course(event, course, |course| {
        let before = map_scale as f64 / course.print_scale as f64;
        let kept = course.print_area.and_then(|area| PaperFrame::stored_paper(&area, before).map(|paper| (paper, area)));
        course.print_scale = scale;
        if let Some((paper, area)) = kept {
            let center = Point::new((area.min_x + area.max_x) / 2.0, (area.min_y + area.max_y) / 2.0);
            let rect = PaperFrame::placed(paper, center, map_scale as f64 / scale as f64);
            course.print_area = Some(MapRect::new(rect.min_x(), rect.min_y(), rect.max_x(), rect.max_y()));
        }
        Ok(())
    })
}

pub fn set_symbol_size_percent(event: &mut Event, percent: i64, course: &CourseID) -> Result<(), EditError> {
    if !Course::SYMBOL_SIZE_PERCENT_RANGE.contains(&percent) {
        return Err(EditError::SymbolSizePercentOutOfRange(percent));
    }
    update_course(event, course, |course| {
        course.symbol_size_percent = percent;
        Ok(())
    })
}

pub fn set_print_area(event: &mut Event, area: Option<MapRect>, course: &CourseID) -> Result<(), EditError> {
    update_course(event, course, |course| {
        course.print_area = area;
        Ok(())
    })
}

pub fn set_climb(event: &mut Event, metres: Option<f64>, course: &CourseID) -> Result<(), EditError> {
    update_course(event, course, |course| {
        course.climb = metres;
        Ok(())
    })
}

pub fn add_special_symbol(
    event: &mut Event,
    symbol: CourseSymbolID,
    points: Vec<MapPoint>,
    courses: Option<Vec<CourseID>>,
    random_bytes: &mut impl FnMut() -> [u8; 16],
) -> SpecialSymbolID {
    let special = SpecialSymbol { id: new_id(random_bytes), symbol, points, angle_degrees: 0.0, courses };
    let id = special.id.clone();
    event.special_symbols.push(special);
    id
}

pub fn move_special_symbol(event: &mut Event, id: &SpecialSymbolID, delta: MapPoint) {
    if let Some(symbol) = event.special_symbols.iter_mut().find(|symbol| &symbol.id == id) {
        symbol.points = symbol.points.iter().map(|point| *point + delta).collect();
    }
}

pub fn delete_special_symbol(event: &mut Event, id: &SpecialSymbolID) {
    event.special_symbols.retain(|symbol| &symbol.id != id);
}

pub fn update_underlay(
    event: &mut Event,
    id: &UnderlayID,
    body: impl FnOnce(&mut Underlay) -> Result<(), EditError>,
) -> Result<(), EditError> {
    let underlay = event.underlays.iter_mut().find(|underlay| &underlay.id == id).ok_or(EditError::NoSuchUnderlay)?;
    body(underlay)
}

pub fn register(event: &mut Event, id: &UnderlayID, correspondences: Vec<Correspondence>) -> Result<RegistrationFit, EditError> {
    let pairs: Vec<PointCorrespondence> =
        correspondences.iter().map(|pair| PointCorrespondence::new(pair.underlay.point(), pair.reference.point())).collect();
    let fit = similarity(&pairs).ok_or(EditError::NotEnoughCorrespondences)?;
    let transform = AffineTransform2D::from(fit.transform);
    update_underlay(event, id, |underlay| {
        underlay.correspondences = correspondences;
        underlay.to_reference = transform;
        Ok(())
    })?;
    Ok(fit)
}

impl EditError {
    pub fn description(&self) -> String {
        match self {
            EditError::NoSuchCourse => "noSuchCourse".to_string(),
            EditError::NoSuchControl => "noSuchControl".to_string(),
            EditError::NoSuchUnderlay => "noSuchUnderlay".to_string(),
            EditError::NoSuchBend => "noSuchBend".to_string(),
            EditError::UnsupportedPrintScale(scale) => format!("unsupportedPrintScale({scale})"),
            EditError::NotEnoughCorrespondences => "notEnoughCorrespondences".to_string(),
            EditError::NoSuchCourseControl => "noSuchCourseControl".to_string(),
            EditError::NoSuchClass => "noSuchClass".to_string(),
            EditError::EmptyClassName => "emptyClassName".to_string(),
            EditError::DuplicateClassName(name) => format!("duplicateClassName({name:?})"),
            EditError::NoSuchTeam => "noSuchTeam".to_string(),
            EditError::NoSuchCompetitor => "noSuchCompetitor".to_string(),
            EditError::Fork(error) => error.message().to_string(),
            EditError::Split(refusal) => refusal.reason().to_string(),
            EditError::Forking(error) => error.message(),
            EditError::InvalidCellSize(size) => format!("invalidCellSize({size:?})"),
            EditError::RefusedCode(refusal) => refusal.reason(),
            EditError::Custom(error) => error.error_description().to_string(),
            EditError::Assignment(reasons) => reasons.join("\n"),
            EditError::SymbolSizePercentOutOfRange(percent) => format!(
                "記号の大きさ {percent} % は {}〜{} % の範囲にしてください",
                Course::SYMBOL_SIZE_PERCENT_RANGE.start(),
                Course::SYMBOL_SIZE_PERCENT_RANGE.end()
            ),
        }
    }
}
