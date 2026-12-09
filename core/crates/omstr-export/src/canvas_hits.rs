use omstr_edit::document_state::DocumentState;
use omstr_edit::map_press::{LaterStageHits, PressInput};
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_path::{Point, Rect};

use crate::canvas_tags::{map_window_tag_hit, split_tag_hit, MissingGlyphs, TagTextMeasure};
use crate::custom_painting::CustomObjectPainting;

pub struct CanvasHitSources<'a> {
    pub measure: &'a dyn TagTextMeasure,
    pub custom: &'a CustomObjectPainting,
    pub description_table: Option<MapRect>,
}

pub fn map_rect(rect: &Rect) -> MapRect {
    MapRect::new(rect.min_x(), rect.min_y(), rect.max_x(), rect.max_y())
}

pub fn print_frame(state: &DocumentState) -> Option<Rect> {
    let course = state.course()?;
    state.view().layout.as_ref()?;
    state.event().print_page(course).map(|page| page.frame)
}

pub fn later_stage_hits(state: &DocumentState, sources: &CanvasHitSources, point: MapPoint, tolerance: f64) -> Result<LaterStageHits, MissingGlyphs> {
    let frame = print_frame(state).map(|frame| map_rect(&frame));
    Ok(LaterStageHits {
        window_handle: state.map_window_handle_hit(point, tolerance),
        window_tag: map_window_tag_hit(state, sources.measure, point, tolerance)?,
        window_line: state.map_window_line_hit(point, tolerance),
        split_tag: split_tag_hit(state, sources.measure, point, tolerance)?,
        print_area: state.print_area_hit(point, tolerance, frame),
        editable_print_area: state.editable_print_area(frame),
        description_table: state.hits_description_table(point, sources.description_table),
        custom_object: sources.custom.hit(Point::new(point.x, point.y), tolerance).cloned(),
    })
}

pub fn canvas_press_input(state: &DocumentState, sources: &CanvasHitSources, point: MapPoint, tolerance: f64) -> Result<PressInput, MissingGlyphs> {
    Ok(PressInput::new(point, tolerance).hits(later_stage_hits(state, sources, point, tolerance)?))
}

pub fn hover_target(state: &mut DocumentState, sources: &CanvasHitSources, point: MapPoint, tolerance: f64) -> Result<Option<omstr_edit::picking::Selection>, MissingGlyphs> {
    let input = canvas_press_input(state, sources, point, tolerance)?;
    Ok(state.hover_target(&input))
}
