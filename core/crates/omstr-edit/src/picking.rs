use omstr_model::course_layout::{CourseLayout, LayoutItem, LayoutOwner};
use omstr_model::event::{Control, ControlID, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, SpecialSymbolID};
use omstr_model::primitives::MapPoint;
use omstr_model::symbology::CourseSymbolID;
use omstr_model::variations::Variation;
use omstr_path::SegmentedPath;

use crate::event_editing::{move_control, move_special_symbol, set_number_offset, EditError};
use crate::leg_editing::{add_bend, bends, move_bend};
use crate::leg_handles::{handles, move_handle, HandleEnd, LegHandle};
use crate::other_branches::{find_other_branches, OtherBranch};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Selection {
    Control(CourseControlID),
    PoolControl(ControlID),
    Number(CourseControlID),
    Leg { from: CourseControlID, to: CourseControlID },
    Bend { from: CourseControlID, to: CourseControlID, index: usize },
    Handle { from: CourseControlID, to: CourseControlID, segment: usize, end: HandleEnd },
    Special(SpecialSymbolID),
}

impl Selection {
    pub fn leg(&self) -> Option<(&CourseControlID, &CourseControlID)> {
        match self {
            Selection::Leg { from, to } | Selection::Bend { from, to, .. } | Selection::Handle { from, to, .. } => Some((from, to)),
            Selection::Control(_) | Selection::PoolControl(_) | Selection::Number(_) | Selection::Special(_) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CourseDisplay {
    Variation,
    Overview,
}

pub struct CourseView<'e> {
    pub event: &'e Event,
    pub course: Option<Course>,
    pub shown_course: Option<Course>,
    pub layout: Option<CourseLayout<'static>>,
    pub shows_overview: bool,
    pub shown_variation: Option<Variation>,
    pub shows_pool_controls: bool,
    pub(crate) other_branches: Vec<OtherBranch>,
}

#[derive(Clone)]
pub(crate) struct CourseViewParts {
    course: Option<Course>,
    shown_course: Option<Course>,
    layout: Option<CourseLayout<'static>>,
    shows_overview: bool,
    shown_variation: Option<Variation>,
    other_branches: Vec<OtherBranch>,
}

fn placed_in<'c>(course: Option<&'c Course>, id: &CourseControlID) -> Option<&'c CourseControl> {
    course?.elements.iter().filter_map(CourseElement::control).find(|placed| &placed.id == id)
}

impl<'e> CourseView<'e> {
    pub fn new(event: &'e Event, course_id: Option<&CourseID>) -> CourseView<'e> {
        CourseView::with(event, course_id, CourseDisplay::Variation, None, true)
    }

    pub fn with(
        event: &'e Event,
        course_id: Option<&CourseID>,
        display: CourseDisplay,
        preferred: Option<&Variation>,
        shows_pool_controls: bool,
    ) -> CourseView<'e> {
        let layout_of = |course: &Course, overview: bool| if overview { event.overview_layout(course).ok() } else { event.layout(course).ok() };
        CourseView::with_layouts(event, course_id, display, preferred, shows_pool_controls, &layout_of)
    }

    pub(crate) fn with_layouts(
        event: &'e Event,
        course_id: Option<&CourseID>,
        display: CourseDisplay,
        preferred: Option<&Variation>,
        shows_pool_controls: bool,
        layout_of: &dyn Fn(&Course, bool) -> Option<CourseLayout<'static>>,
    ) -> CourseView<'e> {
        let course = course_id.and_then(|id| event.course(id)).cloned();
        let mut shown_course = None;
        let mut shown_variation = None;
        if let Some(course) = course.as_ref().filter(|course| course.has_forking_elements()) {
            let preferred = preferred.cloned().unwrap_or_else(Variation::straight);
            if let Some(chosen) = event.variation_preferring(course, &preferred) {
                if let Some(mut flat) = event.flattened(course, &chosen) {
                    flat.name = course.name.clone();
                    shown_course = Some(flat);
                    shown_variation = Some(chosen);
                }
            }
        }
        if shown_course.is_none() {
            shown_course = course.as_ref().map(|course| event.shown_course(course));
        }
        let shows_overview = display == CourseDisplay::Overview && course.as_ref().is_some_and(Course::has_forking_elements);
        let layout = course.as_ref().and_then(|course| {
            if shows_overview {
                return layout_of(course, true);
            }
            if let (Some(_), Some(shown)) = (&shown_variation, &shown_course) {
                return layout_of(shown, false);
            }
            layout_of(course, false)
        });
        let mut view = CourseView {
            event,
            course,
            shown_course,
            layout,
            shows_overview,
            shown_variation,
            shows_pool_controls,
            other_branches: Vec::new(),
        };
        view.other_branches = find_other_branches(&view);
        view
    }

    pub(crate) fn parts(&self) -> CourseViewParts {
        CourseViewParts {
            course: self.course.clone(),
            shown_course: self.shown_course.clone(),
            layout: self.layout.clone(),
            shows_overview: self.shows_overview,
            shown_variation: self.shown_variation.clone(),
            other_branches: self.other_branches.clone(),
        }
    }

    pub(crate) fn from_parts(event: &'e Event, shows_pool_controls: bool, parts: CourseViewParts) -> CourseView<'e> {
        CourseView {
            event,
            course: parts.course,
            shown_course: parts.shown_course,
            layout: parts.layout,
            shows_overview: parts.shows_overview,
            shown_variation: parts.shown_variation,
            shows_pool_controls,
            other_branches: parts.other_branches,
        }
    }

    pub fn other_branches(&self) -> &[OtherBranch] {
        &self.other_branches
    }

    pub fn draws_printed_course(&self) -> bool {
        !self.course.as_ref().is_some_and(Course::has_forking_elements) || self.shows_overview
    }

    pub fn course_control(&self, id: &CourseControlID) -> Option<&CourseControl> {
        placed_in(self.shown_course.as_ref(), id).or_else(|| placed_in(self.course.as_ref(), id))
    }

    pub fn control_id_of(&self, id: &CourseControlID) -> Option<ControlID> {
        self.course_control(id).map(|placed| placed.control_id.clone())
    }

    pub fn leg_controls(&self, from: &CourseControlID, to: &CourseControlID) -> Option<(ControlID, ControlID)> {
        Some((self.control_id_of(from)?, self.control_id_of(to)?))
    }

    pub fn leg_path(&self, from: &ControlID, to: &ControlID) -> Option<SegmentedPath> {
        self.course.as_ref().and_then(|course| self.event.leg_path(from, to, &course.id))
    }

    pub fn pool_controls(&self) -> Vec<&'e Control> {
        if self.shows_overview || !self.shows_pool_controls {
            return Vec::new();
        }
        let used = self.course.as_ref().map(|course| self.event.control_ids_used_by(course)).unwrap_or_default();
        self.event.controls.iter().filter(|control| !used.contains(&control.id)).collect()
    }

    pub fn control_radius(&self) -> f64 {
        self.layout.as_ref().map_or(3.75, |layout| layout.sizing.size(CourseSymbolID::Control, "circleDiameter") / 2.0)
    }

    pub fn pick(
        &self,
        point: MapPoint,
        tolerance: f64,
        editing: Option<(&CourseControlID, &CourseControlID)>,
        accepts: impl Fn(&Selection) -> bool,
    ) -> Option<Selection> {
        if self.shows_overview {
            return None;
        }
        if let (Some((from, to)), Some(course)) = (editing, &self.course) {
            if let Some((a, b)) = self.leg_controls(from, to) {
                let nearest = handles(self.event, &a, &b, &course.id)
                    .into_iter()
                    .map(|handle| (handle, handle.position.distance(&point)))
                    .filter(|(handle, distance)| {
                        *distance <= tolerance
                            && accepts(&Selection::Handle { from: from.clone(), to: to.clone(), segment: handle.segment, end: handle.end })
                    })
                    .min_by(|x, y| x.1.total_cmp(&y.1));
                if let Some((handle, _)) = nearest {
                    return Some(Selection::Handle { from: from.clone(), to: to.clone(), segment: handle.segment, end: handle.end });
                }
            }
        }
        if let Some(shown) = &self.shown_course {
            for (a, b) in self.event.legs_in_order(shown) {
                for (index, bend) in bends(self.event, &a.control_id, &b.control_id, &shown.id).into_iter().enumerate() {
                    if bend.distance(&point) > tolerance {
                        continue;
                    }
                    let selection = Selection::Bend { from: a.id.clone(), to: b.id.clone(), index };
                    if accepts(&selection) {
                        return Some(selection);
                    }
                }
            }
        }
        if let Some(item) = self.layout.as_ref().and_then(|layout| {
            layout.hit(point.point(), tolerance, |owner| CourseView::selection_of(owner).is_some_and(|selection| accepts(&selection)))
        }) {
            return CourseView::selection_of(&item.owner);
        }
        let radius = self.control_radius();
        self.pool_controls()
            .into_iter()
            .map(|control| (control, control.position.distance(&point)))
            .filter(|(control, distance)| *distance <= radius + tolerance && accepts(&Selection::PoolControl(control.id.clone())))
            .min_by(|x, y| x.1.total_cmp(&y.1))
            .map(|(control, _)| Selection::PoolControl(control.id.clone()))
    }

    pub fn selection_of(owner: &LayoutOwner) -> Option<Selection> {
        match owner {
            LayoutOwner::Control(id) => Some(Selection::Control(id.clone())),
            LayoutOwner::Number(id) => Some(Selection::Number(id.clone())),
            LayoutOwner::Leg { from, to } => Some(Selection::Leg { from: from.clone(), to: to.clone() }),
            LayoutOwner::Special(id) => Some(Selection::Special(id.clone())),
            LayoutOwner::CorridorEdge(_) => None,
        }
    }

    pub fn items_of(&self, selection: &Selection) -> Vec<&LayoutItem> {
        self.layout.as_ref().map_or_else(Vec::new, |layout| {
            layout.pickable_items().filter(|item| CourseView::selection_of(&item.owner).as_ref() == Some(selection)).collect()
        })
    }

    pub fn number_center(&self, id: &CourseControlID) -> Option<MapPoint> {
        self.layout.as_ref()?.numbers.iter().find(|number| &number.course_control == id).map(|number| number.center)
    }

    pub fn distance_along_leg(&self, from: &CourseControlID, to: &CourseControlID, nearest_to: MapPoint) -> Option<f64> {
        let (a, b) = self.leg_controls(from, to)?;
        Some(self.leg_path(&a, &b)?.nearest(nearest_to.point()).distance_along)
    }

    pub fn handle(&self, from: &CourseControlID, to: &CourseControlID, segment: usize, end: HandleEnd) -> Option<LegHandle> {
        let (a, b) = self.leg_controls(from, to)?;
        let course = self.course.as_ref()?;
        handles(self.event, &a, &b, &course.id).into_iter().find(|handle| handle.segment == segment && handle.end == end)
    }

    pub fn dragged(
        &self,
        selection: &Selection,
        start: MapPoint,
        current: MapPoint,
        keeping_smooth: bool,
        random_bytes: &mut impl FnMut() -> [u8; 16],
    ) -> Result<Event, EditError> {
        let mut edited = self.event.clone();
        let delta = current - start;
        match selection {
            Selection::Control(id) => {
                let Some(control) = self.control_id_of(id).and_then(|control_id| self.event.control(&control_id)) else { return Ok(edited) };
                move_control(&mut edited, &control.id, control.position + delta)?;
            }
            Selection::PoolControl(id) => {
                let Some(control) = self.event.control(id) else { return Ok(edited) };
                move_control(&mut edited, id, control.position + delta)?;
            }
            Selection::Number(id) => {
                let (Some(course), Some(placed)) = (&self.course, self.course_control(id)) else { return Ok(edited) };
                let (Some(control), Some(centre)) = (self.event.control(&placed.control_id), self.number_center(id)) else { return Ok(edited) };
                set_number_offset(&mut edited, id, &course.id, Some(centre + delta - control.position))?;
            }
            Selection::Bend { from, to, index } => {
                let (Some((a, b)), Some(course)) = (self.leg_controls(from, to), &self.course) else { return Ok(edited) };
                let Some(bend) = bends(self.event, &a, &b, &course.id).get(*index).copied() else { return Ok(edited) };
                move_bend(&mut edited, &a, &b, &course.id, *index, bend + delta, random_bytes)?;
            }
            Selection::Leg { from, to } => {
                let (Some((a, b)), Some(course)) = (self.leg_controls(from, to), &self.course) else { return Ok(edited) };
                let index = add_bend(&mut edited, &a, &b, &course.id, start, random_bytes)?;
                let Some(bend) = bends(&edited, &a, &b, &course.id).get(index).copied() else { return Ok(edited) };
                move_bend(&mut edited, &a, &b, &course.id, index, bend + delta, random_bytes)?;
            }
            Selection::Handle { from, to, segment, end } => {
                let (Some((a, b)), Some(course), Some(handle)) = (self.leg_controls(from, to), &self.course, self.handle(from, to, *segment, *end))
                else {
                    return Ok(edited);
                };
                move_handle(&mut edited, &a, &b, &course.id, *segment, *end, handle.position + delta, keeping_smooth, random_bytes)?;
            }
            Selection::Special(id) => move_special_symbol(&mut edited, id, delta),
        }
        Ok(edited)
    }
}
