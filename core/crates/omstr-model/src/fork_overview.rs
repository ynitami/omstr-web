use std::collections::HashSet;

use crate::course_layout::{CourseLayout, CourseLayoutError, LayoutOwner};
use crate::event::{Course, Event};
use crate::forking::ForkingError;
use crate::symbology::{CourseSymbolCatalog, CourseSymbolID, PurpleLayer};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OverviewLayoutError {
    Layout(CourseLayoutError),
    Forking(ForkingError),
}

impl From<CourseLayoutError> for OverviewLayoutError {
    fn from(error: CourseLayoutError) -> Self {
        OverviewLayoutError::Layout(error)
    }
}

impl From<ForkingError> for OverviewLayoutError {
    fn from(error: ForkingError) -> Self {
        OverviewLayoutError::Forking(error)
    }
}

#[derive(PartialEq, Eq, Hash)]
struct Drawn {
    symbol: CourseSymbolID,
    layer: PurpleLayer,
    rounded_box: Option<[i64; 4]>,
}

impl Event {
    pub fn overview_layout(&self, course: &Course) -> Result<CourseLayout<'static>, OverviewLayoutError> {
        self.overview_layout_with(course, CourseSymbolCatalog::isom2017_2())
    }

    pub fn overview_layout_with<'a>(&self, course: &Course, catalog: &'a CourseSymbolCatalog) -> Result<CourseLayout<'a>, OverviewLayoutError> {
        if !course.has_forking_elements() {
            return Ok(self.layout_with(course, catalog)?);
        }
        let mut drawn: HashSet<Drawn> = HashSet::new();
        let mut items = Vec::new();
        let mut sizing = None;
        for variation in self.output_variations(course)?.variations {
            let Some(flat) = self.flattened(course, &variation) else { continue };
            let layout = self.layout_with(&flat, catalog)?;
            sizing.get_or_insert(layout.sizing);
            for item in layout.items {
                if matches!(item.owner, LayoutOwner::Number(_)) {
                    continue;
                }
                let rounded_box = item
                    .bounding_box()
                    .map(|found| [found.min_x(), found.min_y(), found.max_x(), found.max_y()].map(|value| (value * 1000.0).round() as i64));
                if drawn.insert(Drawn { symbol: item.symbol, layer: item.layer, rounded_box }) {
                    items.push(item);
                }
            }
        }
        let Some(sizing) = sizing else { return Ok(self.layout_with(course, catalog)?) };
        Ok(CourseLayout { course: course.clone(), sizing, items, numbers: Vec::new(), pick_only_items: Vec::new() })
    }
}
