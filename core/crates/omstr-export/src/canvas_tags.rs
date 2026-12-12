use std::collections::HashMap;

use omstr_edit::document_state::canvas_marks::ShownMapWindow;
use omstr_edit::document_state::DocumentState;
use omstr_edit::map_press::{MapWindowHit, PICK_TOLERANCE_POINTS};
use omstr_edit::tool::Tool;
use omstr_model::course_layout::{LayoutOwner, NumberLabel};
use omstr_model::event::{CourseControl, CourseControlID};
use omstr_model::primitives::MapPoint;
use omstr_model::sheet::{SheetID, SheetWindowID};
use omstr_path::{Point, Rect};
use omstr_text::{BundledFace, FontLibrary};

use crate::core_graphics_rect::{contains, intersects};

pub const TAG_FONT_POINTS: f64 = 11.0;
pub const TAG_PADDING_WIDTH_POINTS: f64 = 8.0;
pub const TAG_PADDING_HEIGHT_POINTS: f64 = 2.0;
pub const MAP_WINDOW_TAG_GAP_POINTS: f64 = 4.0;
pub const TAG_STACK_GAP_POINTS: f64 = 2.0;
pub const SPLIT_TAG_DOT_POINTS: f64 = 10.0;
pub const TAGS_MERGE_FROM: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingGlyphs {
    pub text: String,
    pub missing: Vec<char>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextSize {
    pub width: f64,
    pub height: f64,
}

pub trait TagTextMeasure {
    fn measure(&self, text: &str) -> Result<TextSize, MissingGlyphs>;
}

pub struct BundledTagFont<'a>(pub &'a FontLibrary);

impl TagTextMeasure for BundledTagFont<'_> {
    fn measure(&self, text: &str) -> Result<TextSize, MissingGlyphs> {
        let line = self.0.layout_line(text, BundledFace::LatinBold, TAG_FONT_POINTS);
        if !line.missing.is_empty() {
            return Err(MissingGlyphs { text: text.to_string(), missing: line.missing });
        }
        let mut faces: Vec<BundledFace> = line.glyphs.iter().map(|glyph| glyph.face).collect();
        faces.sort();
        faces.dedup();
        if faces.is_empty() {
            faces.push(BundledFace::LatinBold);
        }
        let height = faces
            .into_iter()
            .filter_map(|face| self.0.metrics(face, TAG_FONT_POINTS))
            .map(|metrics| metrics.ascent + metrics.descent + metrics.leading)
            .fold(0.0, f64::max);
        Ok(TextSize { width: line.width, height })
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecordedTagSizes(pub HashMap<String, TextSize>);

impl TagTextMeasure for RecordedTagSizes {
    fn measure(&self, text: &str) -> Result<TextSize, MissingGlyphs> {
        self.0.get(text).copied().ok_or_else(|| MissingGlyphs { text: text.to_string(), missing: Vec::new() })
    }
}

pub fn tag_size(measure: &dyn TagTextMeasure, text: &str, points_per_mm: f64) -> Result<TextSize, MissingGlyphs> {
    let text_size = measure.measure(text)?;
    Ok(TextSize {
        width: (text_size.width + TAG_PADDING_WIDTH_POINTS) / points_per_mm,
        height: (text_size.height + TAG_PADDING_HEIGHT_POINTS) / points_per_mm,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct MapWindowTag {
    pub text: String,
    pub rect: Rect,
    pub sheet: SheetID,
    pub window: SheetWindowID,
    pub selected: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SplitCanvasTag {
    pub text: String,
    pub rect: Rect,
    pub course_control: CourseControlID,
    pub number: usize,
}

pub fn number_list(numbers: &[usize]) -> String {
    let (Some(first), Some(last)) = (numbers.first(), numbers.last()) else { return String::new() };
    if numbers.len() == 1 {
        return first.to_string();
    }
    if *last >= *first && numbers.iter().copied().eq(*first..=*last) {
        return format!("{first}〜{last}");
    }
    numbers.iter().map(usize::to_string).collect::<Vec<_>>().join("・")
}

pub fn overlapping_clusters(tags: &[MapWindowTag]) -> Vec<Vec<MapWindowTag>> {
    let mut clusters: Vec<Vec<usize>> = Vec::new();
    for (index, tag) in tags.iter().enumerate() {
        let touching: Vec<usize> =
            clusters.iter().enumerate().filter(|(_, cluster)| cluster.iter().any(|&member| intersects(&tags[member].rect, &tag.rect))).map(|(at, _)| at).collect();
        let mut merged: Vec<usize> = touching.iter().flat_map(|&at| clusters[at].clone()).chain([index]).collect();
        merged.sort();
        for at in touching.into_iter().rev() {
            clusters.remove(at);
        }
        clusters.push(merged);
    }
    clusters.into_iter().map(|cluster| cluster.into_iter().map(|member| tags[member].clone()).collect()).collect()
}

pub fn stacked(tags: Vec<MapWindowTag>, gap: f64) -> Vec<MapWindowTag> {
    let mut placed: Vec<MapWindowTag> = Vec::new();
    for mut tag in tags {
        while let Some(blocker) = placed.iter().find(|placed| intersects(&placed.rect, &tag.rect)) {
            tag.rect.y = blocker.rect.max_y() + gap;
        }
        placed.push(tag);
    }
    placed
}

pub fn map_window_tags(state: &DocumentState, measure: &dyn TagTextMeasure, points_per_mm: f64) -> Result<Vec<MapWindowTag>, MissingGlyphs> {
    let marks = state.shown_map_windows();
    let gap = MAP_WINDOW_TAG_GAP_POINTS / points_per_mm;
    let tag = |text: String, top_left: MapPoint, mark: &ShownMapWindow| -> Result<MapWindowTag, MissingGlyphs> {
        let size = tag_size(measure, &text, points_per_mm)?;
        Ok(MapWindowTag {
            text,
            rect: Rect::new(top_left.x, top_left.y + gap, size.width, size.height),
            sheet: mark.sheet.clone(),
            window: mark.window.clone(),
            selected: mark.selected,
        })
    };
    let mut tags = Vec::new();
    for sheet in state.event().sheets.iter().map(|sheet| &sheet.id) {
        let mut group: Vec<&ShownMapWindow> = marks.iter().filter(|mark| !mark.selected && &mark.sheet == sheet).collect();
        group.sort_by_key(|mark| mark.number);
        let single = group.iter().map(|mark| tag(mark.label.clone(), mark.top_left, mark)).collect::<Result<Vec<_>, _>>()?;
        for cluster in overlapping_clusters(&single) {
            let representative =
                cluster.iter().filter_map(|tag| group.iter().find(|mark| mark.window == tag.window)).min_by_key(|mark| mark.number);
            let Some(mark) = representative.filter(|_| cluster.len() >= TAGS_MERGE_FROM) else {
                tags.extend(cluster);
                continue;
            };
            let mut numbers: Vec<usize> =
                cluster.iter().map(|tag| group.iter().find(|mark| mark.window == tag.window).map_or(0, |mark| mark.number)).collect();
            numbers.sort();
            let name = state.event().sheet(sheet).map(|sheet| sheet.name.clone()).unwrap_or_default();
            let left = cluster.iter().map(|tag| tag.rect.min_x()).reduce(f64::min).unwrap_or(mark.top_left.x);
            let top = cluster.iter().map(|tag| tag.rect.min_y()).reduce(f64::max).map_or(mark.top_left.y, |y| y - gap);
            tags.push(tag(format!("{name}・窓 {}", number_list(&numbers)), MapPoint::new(left, top), mark)?);
        }
    }
    if let Some(selected) = marks.iter().find(|mark| mark.selected) {
        tags.push(tag(selected.label.clone(), selected.top_left, selected)?);
    }
    Ok(stacked(tags, TAG_STACK_GAP_POINTS / points_per_mm))
}

pub fn away_from_number(label: Option<&NumberLabel>, center: Point) -> Point {
    #[expect(clippy::approx_constant, reason = "Swift 版の awayFromNumber と同じ 4 桁の値にする")]
    let fallback = Point::new(0.7071, -0.7071);
    let Some(label) = label else { return fallback };
    let dx = center.x - label.center.x;
    let dy = center.y - label.center.y;
    let length = dx.hypot(dy);
    if length <= 0.0 {
        return fallback;
    }
    Point::new(dx / length, dy / length)
}

pub fn split_tags(state: &DocumentState, measure: &dyn TagTextMeasure, points_per_mm: f64) -> Result<Vec<SplitCanvasTag>, MissingGlyphs> {
    if !state.shows_split_tags() {
        return Ok(Vec::new());
    }
    let view = state.view();
    let (Some(course), Some(layout)) = (state.course(), view.layout.as_ref()) else { return Ok(Vec::new()) };
    let starts: Vec<(&CourseControl, usize)> = course
        .split_ranges()
        .into_iter()
        .skip(1)
        .filter_map(|range| course.elements.get(*range.bounds.start()).and_then(|element| element.control()).map(|control| (control, range.number)))
        .collect();
    let mut groups: Vec<(&CourseControl, Vec<usize>)> = Vec::new();
    for (control, number) in starts {
        match groups.iter_mut().find(|(grouped, _)| grouped.control_id == control.control_id) {
            Some((_, numbers)) => numbers.push(number),
            None => groups.push((control, vec![number])),
        }
    }
    let gap = MAP_WINDOW_TAG_GAP_POINTS / points_per_mm;
    let mut tags = Vec::new();
    for (control, mut numbers) in groups {
        let Some(position) = state.event().control(&control.control_id).map(|found| found.position) else { continue };
        let center = Point::new(position.x, position.y);
        let radius = layout
            .items
            .iter()
            .filter(|item| item.owner == LayoutOwner::Control(control.id.clone()))
            .filter_map(|item| item.bounding_box())
            .map(|bounds| bounds.width.max(bounds.height) / 2.0)
            .reduce(f64::max)
            .unwrap_or(3.0);
        let direction = away_from_number(layout.numbers.iter().find(|label| label.course_control == control.id), center);
        numbers.sort();
        let text = format!("ここから分割範囲 {}", numbers.iter().map(usize::to_string).collect::<Vec<_>>().join("・"));
        let mut size = tag_size(measure, &text, points_per_mm)?;
        size.width += SPLIT_TAG_DOT_POINTS / points_per_mm;
        let anchor = Point::new(center.x + direction.x * (radius + gap), center.y + direction.y * (radius + gap));
        let x = if direction.x >= 0.0 { anchor.x } else { anchor.x - size.width };
        let y = if direction.y >= 0.0 { anchor.y } else { anchor.y - size.height };
        tags.push(SplitCanvasTag {
            text,
            rect: Rect::new(x, y, size.width, size.height),
            course_control: control.id.clone(),
            number: numbers.first().copied().unwrap_or(2),
        });
    }
    Ok(tags)
}

pub fn points_per_mm_of_tolerance(tolerance: f64) -> f64 {
    PICK_TOLERANCE_POINTS / tolerance
}

pub fn map_window_tag_hit(state: &DocumentState, measure: &dyn TagTextMeasure, point: MapPoint, tolerance: f64) -> Result<Option<MapWindowHit>, MissingGlyphs> {
    if state.tool() != &Tool::Select || !state.shows_map_windows() {
        return Ok(None);
    }
    let tags = map_window_tags(state, measure, points_per_mm_of_tolerance(tolerance))?;
    Ok(tags.iter().rev().find(|tag| contains(&tag.rect, Point::new(point.x, point.y))).map(|tag| MapWindowHit::new(tag.sheet.clone(), tag.window.clone())))
}

pub fn split_tag_hit(state: &DocumentState, measure: &dyn TagTextMeasure, point: MapPoint, tolerance: f64) -> Result<Option<CourseControlID>, MissingGlyphs> {
    if state.tool() != &Tool::Select || !state.shows_split_tags() {
        return Ok(None);
    }
    let tags = split_tags(state, measure, points_per_mm_of_tolerance(tolerance))?;
    Ok(tags.iter().rev().find(|tag| contains(&tag.rect, Point::new(point.x, point.y))).map(|tag| tag.course_control.clone()))
}
