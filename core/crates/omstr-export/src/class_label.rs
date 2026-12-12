use omstr_edit::swift_text::same;
use omstr_model::course_layout::LayoutItem;
use omstr_model::event::{Course, CourseID, Event};
use omstr_model::rects::{rect_applying, rect_intersection};
use omstr_path::{AffineTransform, Point, Rect};
use omstr_text::{BundledFace, FontLibrary};

pub const CLASS_LABEL_FONT_NAME: &str = "Helvetica-Bold";
pub const CLASS_LABEL_FACE: BundledFace = BundledFace::LatinBold;
pub const CLASS_LABEL_FONT_SIZE: f64 = 5.0;
pub const CLASS_LABEL_MARGIN: f64 = 5.0;
pub const CLASS_LABEL_PADDING: f64 = 1.0;
pub const LEAST_INK_TOLERANCE: f64 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LabelSize {
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClassLabel {
    pub text: String,
    pub origin: Point,
    pub size: LabelSize,
}

impl ClassLabel {
    pub fn frame(&self) -> Rect {
        Rect::new(self.origin.x, self.origin.y, self.size.width, self.size.height)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LabelPage {
    pub paper_size: LabelSize,
    pub print_area: Rect,
    pub canonical_to_paper: AffineTransform,
}

pub fn class_names(event: &Event, course: &CourseID) -> Vec<String> {
    let is_course = |id: &Option<CourseID>| id.as_ref().is_some_and(|id| same(id.raw_value(), course.raw_value()));
    event
        .classes
        .iter()
        .filter(|class| is_course(&class.course_id) || class.relay_legs.as_ref().is_some_and(|legs| legs.iter().any(|leg| is_course(&leg.course_id))))
        .map(|class| class.name.clone())
        .collect()
}

pub fn label_text(event: &Event, course: &Course) -> Option<String> {
    label_text_for(&course.name, &class_names(event, &course.id))
}

pub fn label_text_for(title: &str, names: &[String]) -> Option<String> {
    (!names.is_empty()).then(|| format!("{title}: {}", names.join(", ")))
}

pub fn team_leg_text(class_name: &str, team: i64, leg: i64, variation: &str) -> String {
    format!("{class_name} チーム {team}・{leg} 走: {variation}")
}

pub fn measure(text: &str, fonts: &FontLibrary) -> LabelSize {
    let line = fonts.layout_line(text, CLASS_LABEL_FACE, CLASS_LABEL_FONT_SIZE);
    let mut faces: Vec<BundledFace> = line.glyphs.iter().map(|glyph| glyph.face).collect();
    if faces.is_empty() {
        faces.push(CLASS_LABEL_FACE);
    }
    let (ascent, descent) = faces.iter().filter_map(|face| fonts.metrics(*face, CLASS_LABEL_FONT_SIZE)).fold((0.0_f64, 0.0_f64), |(ascent, descent), metrics| (ascent.max(metrics.ascent), descent.max(metrics.descent)));
    LabelSize { width: line.width, height: ascent + descent }
}

pub fn make_for_course(event: &Event, course: &Course, items: &[LayoutItem], page: &LabelPage, ink: Option<&dyn Fn(Rect) -> f64>, fonts: &FontLibrary) -> Option<ClassLabel> {
    label_text(event, course).map(|text| make(&text, items, page, ink, None, fonts))
}

pub fn make(text: &str, items: &[LayoutItem], page: &LabelPage, ink: Option<&dyn Fn(Rect) -> f64>, reserved: Option<Rect>, fonts: &FontLibrary) -> ClassLabel {
    make_measured(text, measure(text, fonts), items, page, ink, reserved)
}

pub fn make_measured(text: &str, text_size: LabelSize, items: &[LayoutItem], page: &LabelPage, ink: Option<&dyn Fn(Rect) -> f64>, reserved: Option<Rect>) -> ClassLabel {
    let size = LabelSize { width: text_size.width + 2.0 * CLASS_LABEL_PADDING, height: text_size.height + 2.0 * CLASS_LABEL_PADDING };
    let paper = Rect::new(0.0, 0.0, page.paper_size.width, page.paper_size.height);
    let printed = rect_intersection(&rect_applying(&page.print_area, &page.canonical_to_paper), &paper).unwrap_or(paper);
    let reserved_ink = |spot: Rect| match reserved {
        Some(reserved) if overlaps(&spot, &reserved) => spot.width * spot.height,
        _ => 0.0,
    };
    let origin = match ink {
        Some(ink) => origin_of(least_inked_edge_spot(size, printed, |spot| ink(spot) + reserved_ink(spot))),
        None => {
            let obstacles: Vec<Rect> = items.iter().filter_map(LayoutItem::bounding_box).map(|bounds| rect_applying(&bounds, &page.canonical_to_paper)).chain(reserved).collect();
            origin_of(emptiest_corner(size, printed, &obstacles))
        }
    };
    ClassLabel { text: text.to_owned(), origin, size }
}

fn origin_of(rect: Rect) -> Point {
    Point::new(rect.x, rect.y)
}

fn overlaps(a: &Rect, b: &Rect) -> bool {
    a.min_x() < b.max_x() && b.min_x() < a.max_x() && a.min_y() < b.max_y() && b.min_y() < a.max_y()
}

fn inner_area(area: Rect) -> Option<Rect> {
    let (width, height) = (area.width - 2.0 * CLASS_LABEL_MARGIN, area.height - 2.0 * CLASS_LABEL_MARGIN);
    (width >= 0.0 && height >= 0.0).then_some(Rect { x: area.x + CLASS_LABEL_MARGIN, y: area.y + CLASS_LABEL_MARGIN, width, height })
}

fn spot(origin: Point, size: LabelSize) -> Rect {
    Rect { x: origin.x, y: origin.y, width: size.width, height: size.height }
}

const NULL_ORIGIN: Point = Point::new(f64::INFINITY, f64::INFINITY);

pub fn edge_spots(size: LabelSize, area: Rect, step: f64) -> Vec<Rect> {
    let Some(inner) = inner_area(area) else { return vec![spot(NULL_ORIGIN, size)] };
    if !(inner.width >= size.width && inner.height >= size.height) {
        return vec![spot(Point::new(inner.x, inner.y), size)];
    }
    let (left, right, bottom, top) = (inner.min_x(), inner.max_x() - size.width, inner.min_y(), inner.max_y() - size.height);
    let corners = [Point::new(left, top), Point::new(right, top), Point::new(left, bottom), Point::new(right, bottom)];
    let xs = stride_to(left + step, right, step);
    let ys = stride_to(top - step, bottom, -step);
    let along = xs
        .iter()
        .map(|x| Point::new(*x, top))
        .chain(ys.iter().map(|y| Point::new(left, *y)))
        .chain(ys.iter().map(|y| Point::new(right, *y)))
        .chain(xs.iter().map(|x| Point::new(*x, bottom)));
    corners.into_iter().chain(along).map(|origin| spot(origin, size)).collect()
}

pub fn stride_to(start: f64, end: f64, step: f64) -> Vec<f64> {
    let mut values = Vec::new();
    let mut index = 0.0_f64;
    loop {
        let value = index.mul_add(step, start);
        let before_end = if step > 0.0 { value < end } else { value > end };
        if !before_end {
            return values;
        }
        values.push(value);
        index += 1.0;
    }
}

pub fn least_inked_edge_spot(size: LabelSize, area: Rect, ink: impl Fn(Rect) -> f64) -> Rect {
    let scored: Vec<(Rect, f64)> = edge_spots(size, area, 1.0).into_iter().map(|spot| (spot, ink(spot))).collect();
    let least = scored.iter().map(|(_, ink)| *ink).reduce(f64::min).unwrap_or(0.0);
    scored.iter().find(|(_, ink)| *ink <= least + LEAST_INK_TOLERANCE).map(|(spot, _)| *spot).unwrap_or(scored[0].0)
}

pub fn emptiest_corner(size: LabelSize, area: Rect, obstacles: &[Rect]) -> Rect {
    let inner = inner_area(area).unwrap_or(Rect { x: f64::INFINITY, y: f64::INFINITY, width: 0.0, height: 0.0 });
    let corners = [
        Point::new(inner.min_x(), inner.max_y() - size.height),
        Point::new(inner.max_x() - size.width, inner.max_y() - size.height),
        Point::new(inner.min_x(), inner.min_y()),
        Point::new(inner.max_x() - size.width, inner.min_y()),
    ]
    .map(|origin| spot(origin, size));
    let covered = |rect: &Rect| obstacles.iter().filter_map(|obstacle| rect_intersection(rect, obstacle)).map(|overlap| overlap.width * overlap.height).sum::<f64>();
    let mut best = 0;
    let mut least = covered(&corners[0]);
    for (index, corner) in corners.iter().enumerate().skip(1) {
        let area = covered(corner);
        if area < least {
            best = index;
            least = area;
        }
    }
    corners[best]
}

#[derive(Clone, Debug, PartialEq)]
pub struct InkGrid {
    pub width: usize,
    pub height: usize,
    pub pixels_per_millimetre: f64,
    integral: Vec<f64>,
}

impl InkGrid {
    pub fn new(width: usize, height: usize, pixels_per_millimetre: f64, bottom_up_ink: &[f64]) -> InkGrid {
        let mut integral = vec![0.0; (width + 1) * (height + 1)];
        for row in 0..height {
            let mut running = 0.0;
            for column in 0..width {
                running += bottom_up_ink[row * width + column];
                integral[(row + 1) * (width + 1) + column + 1] = integral[row * (width + 1) + column + 1] + running;
            }
        }
        InkGrid { width, height, pixels_per_millimetre, integral }
    }

    pub fn ink(&self, rect: Option<Rect>) -> f64 {
        let Some(rect) = rect else { return f64::INFINITY };
        if ![rect.min_x(), rect.min_y(), rect.max_x(), rect.max_y()].iter().all(|value| value.is_finite()) {
            return f64::INFINITY;
        }
        let clamp = |value: f64, limit: usize| (value as i64).clamp(0, limit as i64) as usize;
        let min_x = clamp((rect.min_x() * self.pixels_per_millimetre).floor(), self.width);
        let max_x = clamp((rect.max_x() * self.pixels_per_millimetre).ceil(), self.width);
        let min_y = clamp((rect.min_y() * self.pixels_per_millimetre).floor(), self.height);
        let max_y = clamp((rect.max_y() * self.pixels_per_millimetre).ceil(), self.height);
        let at = |x: usize, y: usize| self.integral[y * (self.width + 1) + x];
        at(max_x, max_y) - at(min_x, max_y) - at(max_x, min_y) + at(min_x, min_y)
    }
}
