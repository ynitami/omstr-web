use std::cell::RefCell;
use std::ops::RangeInclusive;

use omstr_model::course_layout::CourseLayout;
use omstr_model::event::{ControlID, Course, CourseID, Event};
use omstr_model::layout_reuse::LayoutReuse;
use omstr_model::paper_frame::PaperFrame;
use omstr_model::print_page::{layout_extent, PrintPage};
use omstr_model::sheet::{PrintSheet, SheetID};
use omstr_model::sheet_layout::{PivotLayoutRequest, SheetWindowLayout};
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_model::variations::Variation;

use crate::leg_plus::{leg_pluses, LegPlus};
use crate::leg_trace::ControlCircle;
use crate::picking::{CourseDisplay, CourseView, CourseViewParts};

#[derive(Clone, PartialEq)]
struct ViewKey {
    course_id: Option<CourseID>,
    display: CourseDisplay,
    preferred: Option<Variation>,
    shows_pool_controls: bool,
}

#[derive(PartialEq)]
struct PlusKey {
    from: ControlID,
    to: ControlID,
    course: CourseID,
    map_per_point: f64,
    circles: Vec<ControlCircle>,
}

#[derive(PartialEq)]
struct PivotKey {
    course: CourseID,
    rotation_bits: u64,
    bounds: Option<RangeInclusive<usize>>,
}

struct KeptPivots {
    unplaced: Event,
    layouts: Vec<(PivotKey, Option<CourseLayout<'static>>)>,
}

struct KeptLayouts {
    event: Event,
    layouts: Vec<(Course, bool, Option<CourseLayout<'static>>)>,
    views: Vec<(ViewKey, CourseViewParts)>,
    print_pages: Vec<(Course, Option<PrintPage>)>,
    pluses: Vec<(PlusKey, Vec<LegPlus>)>,
    windows: Vec<(SheetID, Vec<SheetWindowLayout<'static>>)>,
}

const KEPT_EVENTS: usize = 2;
const KEPT_PLUSES: usize = 4;
const KEPT_PIVOTS: usize = 16;

#[derive(Default)]
pub struct CourseLayouts {
    kept: RefCell<Vec<KeptLayouts>>,
    pivots: RefCell<Option<KeptPivots>>,
    reuse: LayoutReuse,
}

fn placed_like(mut layout: CourseLayout<'static>, course: Option<&Course>) -> CourseLayout<'static> {
    if let Some(course) = course {
        layout.course.print_area = course.print_area;
        layout.course.description_placement = course.description_placement;
    }
    layout
}

fn unplaced(event: &Event) -> Event {
    let mut copy = event.clone();
    copy.sheets.clear();
    for course in &mut copy.courses {
        course.print_area = None;
        course.description_placement = None;
    }
    copy
}

impl CourseLayouts {
    fn kept_for<R>(&self, event: &Event, read: impl FnOnce(&mut KeptLayouts) -> R) -> R {
        let mut kept = self.kept.borrow_mut();
        match kept.iter().position(|kept| &kept.event == event) {
            Some(index) => kept[..=index].rotate_right(1),
            None => {
                kept.insert(0, KeptLayouts { event: event.clone(), layouts: Vec::new(), views: Vec::new(), print_pages: Vec::new(), pluses: Vec::new(), windows: Vec::new() });
                kept.truncate(KEPT_EVENTS);
            }
        }
        read(&mut kept[0])
    }

    pub fn layout(&self, event: &Event, course: &Course, overview: bool) -> Option<CourseLayout<'static>> {
        let overview = overview && course.has_forking_elements();
        let known = self.kept_for(event, |kept| kept.layouts.iter().find(|(known, kind, _)| *kind == overview && known == course).map(|(_, _, layout)| layout.clone()));
        if let Some(layout) = known {
            return layout;
        }
        let layout = if overview { event.overview_layout(course).ok() } else { event.layout_reusing(course, &self.reuse).ok() };
        self.kept_for(event, |kept| kept.layouts.push((course.clone(), overview, layout.clone())));
        layout
    }

    pub fn view<'e>(&self, event: &'e Event, course_id: Option<&CourseID>, display: CourseDisplay, preferred: Option<&Variation>, shows_pool_controls: bool) -> CourseView<'e> {
        let key = ViewKey { course_id: course_id.cloned(), display, preferred: preferred.cloned(), shows_pool_controls };
        let known = self.kept_for(event, |kept| kept.views.iter().find(|(known, _)| known == &key).map(|(_, parts)| parts.clone()));
        if let Some(parts) = known {
            return CourseView::from_parts(event, shows_pool_controls, parts);
        }
        let view = CourseView::with_layouts(event, course_id, display, preferred, shows_pool_controls, &|course, overview| self.layout(event, course, overview));
        self.kept_for(event, |kept| kept.views.push((key, view.parts())));
        view
    }

    pub fn print_page(&self, event: &Event, course: &Course) -> Option<PrintPage> {
        let known = self.kept_for(event, |kept| kept.print_pages.iter().find(|(known, _)| known == course).map(|(_, page)| page.clone()));
        if let Some(page) = known {
            return page;
        }
        let page = self.print_page_of(event, course);
        self.kept_for(event, |kept| kept.print_pages.push((course.clone(), page.clone())));
        page
    }

    pub fn leg_pluses(&self, event: &Event, from: &ControlID, to: &ControlID, course: &CourseID, map_per_point: f64, circles: &[ControlCircle]) -> Vec<LegPlus> {
        let key = PlusKey { from: from.clone(), to: to.clone(), course: course.clone(), map_per_point, circles: circles.to_vec() };
        let known = self.kept_for(event, |kept| {
            let index = kept.pluses.iter().position(|(known, _)| known == &key)?;
            kept.pluses[..=index].rotate_right(1);
            Some(kept.pluses[0].1.clone())
        });
        if let Some(pluses) = known {
            return pluses;
        }
        let pluses = leg_pluses(event, from, to, course, map_per_point, circles);
        self.kept_for(event, |kept| {
            kept.pluses.insert(0, (key, pluses.clone()));
            kept.pluses.truncate(KEPT_PLUSES);
        });
        pluses
    }

    pub fn window_layouts(&self, event: &Event, sheet: &PrintSheet) -> Vec<SheetWindowLayout<'static>> {
        let known = self.kept_for(event, |kept| kept.windows.iter().find(|(id, _)| id == &sheet.id).map(|(_, layouts)| layouts.clone()));
        if let Some(layouts) = known {
            return layouts;
        }
        let unplaced = unplaced(event);
        let layouts = event.window_layouts_reusing(sheet, CourseSymbolCatalog::isom2017_2(), &|request| self.pivot_layout(event, &unplaced, request));
        self.kept_for(event, |kept| kept.windows.push((sheet.id.clone(), layouts.clone())));
        layouts
    }

    fn pivot_layout(&self, event: &Event, unplaced: &Event, request: PivotLayoutRequest<'_, 'static>) -> Option<CourseLayout<'static>> {
        let key = PivotKey { course: request.course.clone(), rotation_bits: request.rotation_degrees.to_bits(), bounds: request.range.map(|range| range.bounds.clone()) };
        {
            let mut pivots = self.pivots.borrow_mut();
            if pivots.as_ref().is_none_or(|kept| &kept.unplaced != unplaced) {
                *pivots = Some(KeptPivots { unplaced: unplaced.clone(), layouts: Vec::new() });
            }
            if let Some((_, layout)) = pivots.as_ref().and_then(|kept| kept.layouts.iter().find(|(known, _)| known == &key)) {
                return layout.clone().map(|layout| placed_like(layout, event.course(request.course)));
            }
        }
        let layout = (request.compute)();
        if let Some(kept) = self.pivots.borrow_mut().as_mut() {
            kept.layouts.insert(0, (key, layout.clone()));
            kept.layouts.truncate(KEPT_PIVOTS);
        }
        layout
    }

    pub fn paper_frame(&self, event: &Event, course: &Course) -> Option<PaperFrame> {
        let source = event.course(&course.id).unwrap_or(course);
        let extent = self.layout(event, source, true).as_ref().and_then(layout_extent);
        event.paper_frame(course, extent)
    }

    fn print_page_of(&self, event: &Event, course: &Course) -> Option<PrintPage> {
        let automatic = if course.print_area.is_none() {
            let source = event.course(&course.id).unwrap_or(course);
            let extent = self.layout(event, source, true).as_ref().and_then(layout_extent);
            event.automatic_print_content_around(course, extent)
        } else {
            None
        };
        event.print_page_with(course, automatic)
    }
}
