use std::cell::RefCell;
use std::rc::Rc;

use omstr_path::{NearestFinder, Point, SegmentedPath};

use crate::course_layout::{LayoutItem, LayoutOwner};
use crate::event::Leg;
use crate::number_glyphs::TextSize;
use crate::number_placement::Obstacle;

const KEPT_LEGS: usize = 512;
const KEPT_NUMBERS: usize = 512;
const KEPT_FINDERS: usize = 64;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LegInputs {
    pub(crate) full: SegmentedPath,
    pub(crate) leg: Option<Leg>,
    pub(crate) from: (Point, f64),
    pub(crate) to: (Point, f64),
    pub(crate) clearances: Vec<(Point, f64)>,
    pub(crate) owner: LayoutOwner,
    pub(crate) print_factor: f64,
    pub(crate) map_to_print: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NumberInputs {
    pub(crate) control: Point,
    pub(crate) distance_from_center: f64,
    pub(crate) text_size: TextSize,
    pub(crate) obstacles: Vec<Obstacle>,
}

#[derive(Default)]
pub struct LayoutReuse {
    legs: RefCell<Vec<(LegInputs, Vec<LayoutItem>)>>,
    numbers: RefCell<Vec<(NumberInputs, Point)>>,
    finders: RefCell<Vec<(SegmentedPath, Rc<NearestFinder>)>>,
}

impl LayoutReuse {
    pub(crate) fn leg_items(&self, inputs: LegInputs, build: impl FnOnce(&LegInputs) -> Vec<LayoutItem>) -> Vec<LayoutItem> {
        let mut legs = self.legs.borrow_mut();
        if let Some(index) = legs.iter().position(|(kept, _)| kept == &inputs) {
            let hit = legs.remove(index);
            let items = hit.1.clone();
            legs.insert(0, hit);
            return items;
        }
        let items = build(&inputs);
        legs.insert(0, (inputs, items.clone()));
        legs.truncate(KEPT_LEGS);
        items
    }

    pub(crate) fn number_center(&self, inputs: NumberInputs, place: impl FnOnce(&NumberInputs) -> Point) -> Point {
        let mut numbers = self.numbers.borrow_mut();
        if let Some(index) = numbers.iter().position(|(kept, _)| kept == &inputs) {
            let hit = numbers.remove(index);
            let center = hit.1;
            numbers.insert(0, hit);
            return center;
        }
        let center = place(&inputs);
        numbers.insert(0, (inputs, center));
        numbers.truncate(KEPT_NUMBERS);
        center
    }

    pub(crate) fn finder_of(&self, path: &SegmentedPath) -> Rc<NearestFinder> {
        let mut finders = self.finders.borrow_mut();
        if let Some(index) = finders.iter().position(|(kept, _)| kept == path) {
            let hit = finders.remove(index);
            let finder = Rc::clone(&hit.1);
            finders.insert(0, hit);
            return finder;
        }
        let finder = Rc::new(path.nearest_finder());
        finders.insert(0, (path.clone(), Rc::clone(&finder)));
        finders.truncate(KEPT_FINDERS);
        finder
    }
}
