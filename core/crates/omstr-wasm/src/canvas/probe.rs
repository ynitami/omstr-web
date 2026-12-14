use omstr_edit::course_layouts::CourseLayouts;
use omstr_edit::map_press::PressInput;
use omstr_edit::mask_editing::add_mask_edit;
use omstr_model::course_mask::{MaskEdit, MaskEditID, MaskEditOperation, MaskShape};
use omstr_edit::leg_trace::{LegTrace, TraceTolerance};
use omstr_model::event::{CourseControlID, CourseID};
use omstr_model::north_lines::NorthLineSymbols;
use omstr_model::primitives::{MapPoint, MapRect};
use omstr_export::canvas_scene::{CanvasCache, TileLayer};
use serde_json::json;
use wasm_bindgen::prelude::*;

use super::{counting_ids, decoded, CanvasSession};

#[wasm_bindgen]
pub struct CanvasProbe;

#[wasm_bindgen]
impl CanvasProbe {
    pub fn session_with_counting_ids(project: &[u8]) -> Result<CanvasSession, JsError> {
        Ok(CanvasSession::open(decoded(project)?, counting_ids()))
    }

    pub fn hits(session: &mut CanvasSession, x: f64, y: f64, tolerance: f64) -> Result<String, JsError> {
        session.hit_report(x, y, tolerance)
    }

    pub fn hover(session: &mut CanvasSession, x: f64, y: f64, tolerance: f64) -> Result<String, JsError> {
        let found = session.found_hover(x, y, tolerance)?;
        Ok(format!("{found:?}"))
    }

    pub fn hover_without_hits(session: &mut CanvasSession, x: f64, y: f64, tolerance: f64) -> String {
        format!("{:?}", session.state.hover_target(&PressInput::new(MapPoint::new(x, y), tolerance)))
    }

    pub fn click(session: &mut CanvasSession, x: f64, y: f64, tolerance: f64) -> Result<String, JsError> {
        let hits = session.hit_report(x, y, tolerance)?;
        let input = session.press_input(x, y, tolerance)?;
        session.state.press_down(&input);
        let outcome = session.state.press_up();
        session.cache.refresh(&session.state);
        Ok(format!("hits {hits}\noutcome {outcome:?}\nselection {:?}", session.state.selection()))
    }

    pub fn trace_bend_counts(session: &CanvasSession, from: &str, to: &str, points: Vec<f64>, map_per_point: f64) -> Vec<u32> {
        let view = session.state.view();
        let (Some(start), Some(end)) = (view.trace_circle(&CourseControlID::new(from)), view.trace_circle(&CourseControlID::new(to))) else { return Vec::new() };
        let points = points.as_chunks::<2>().0.iter().map(|&[x, y]| MapPoint::new(x, y)).collect();
        let Some(fits) = LegTrace::new(points, map_per_point, start, end).fitted() else { return Vec::new() };
        TraceTolerance::ALL_CASES.iter().map(|&tolerance| u32::try_from(fits[tolerance].bends.len()).unwrap_or(u32::MAX)).collect()
    }

    pub fn press_up(session: &mut CanvasSession) -> String {
        let outcome = session.state.press_up();
        session.cache.refresh(&session.state);
        format!("{outcome:?}")
    }

    pub fn overlay_without_kept_layouts(session: &mut CanvasSession, points_per_mm: f64, viewport: Vec<f64>, hover_at: Vec<f64>) -> Result<String, JsError> {
        let kept = session.state.replace_kept_layouts(CourseLayouts::default());
        let fresh = session.overlay(points_per_mm, viewport, hover_at, Vec::new());
        session.state.replace_kept_layouts(kept);
        fresh
    }

    pub fn layers_against_rebuilt(session: &mut CanvasSession) -> String {
        let kept = session.state.replace_kept_layouts(CourseLayouts::default());
        let rebuilt = CanvasCache::<u32>::default().layers(&session.state, &session.underlays, &session.fonts).layers;
        session.state.replace_kept_layouts(kept);
        let same = |drawn: &TileLayer, built: &TileLayer| {
            (&drawn.content, drawn.extent, drawn.opacity, drawn.blend, drawn.whitening) == (&built.content, built.extent, built.opacity, built.blend, built.whitening)
        };
        let drawn_ids: Vec<&str> = session.layers.iter().map(|layer| layer.id.as_str()).collect();
        let differing: Vec<&str> = session
            .layers
            .iter()
            .filter(|drawn| !rebuilt.iter().any(|built| built.id == drawn.id && same(drawn, built)))
            .map(|drawn| drawn.id.as_str())
            .chain(rebuilt.iter().filter(|built| !drawn_ids.contains(&built.id.as_str())).map(|built| built.id.as_str()))
            .collect();
        json!({ "drawn": drawn_ids, "differing": differing }).to_string()
    }

    pub fn pluses_against_rebuilt(session: &mut CanvasSession, tolerance: f64) -> String {
        let listed = |session: &CanvasSession| -> Vec<[f64; 3]> {
            session.state.pick_context(tolerance).pluses.iter().map(|plus| [plus.segment as f64, plus.position.x, plus.position.y]).collect()
        };
        let kept_pluses = listed(session);
        let kept = session.state.replace_kept_layouts(CourseLayouts::default());
        let rebuilt = listed(session);
        session.state.replace_kept_layouts(kept);
        json!({ "kept": kept_pluses, "rebuilt": rebuilt }).to_string()
    }

    pub fn snapshot(session: &CanvasSession) -> String {
        format!("{:?}\n{:?}\n{}", session.state.event(), session.state.selection(), session.state.undo_count())
    }

    pub fn add_white_rectangle(session: &mut CanvasSession, course: &str, min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Result<(), JsError> {
        let edit = MaskEdit { id: MaskEditID::new("canvas-check-white"), operation: MaskEditOperation::AddWhite, shape: MaskShape::Rectangle(MapRect::new(min_x, min_y, max_x, max_y)), is_enabled: true };
        session.edited(|event| add_mask_edit(event, edit, &CourseID::new(course), None).map(|_| ()).map_err(|error| format!("{error:?}")))
    }

    pub fn move_course_control(session: &mut CanvasSession, course: &str, index: usize, dx: f64, dy: f64) -> Result<(), JsError> {
        session.edited(|event| {
            let course = event.courses.iter().find(|candidate| candidate.id.raw_value() == course).ok_or("コースが無い")?;
            let control = course.course_controls().get(index).map(|entry| entry.control_id.clone()).ok_or("その順のコントロールが無い")?;
            let moved = event.controls.iter_mut().find(|candidate| candidate.id == control).ok_or("コントロールが無い")?;
            moved.position.x += dx;
            moved.position.y += dy;
            Ok(())
        })
    }

    pub fn move_underlay(session: &mut CanvasSession, underlay: &str, dx: f64, dy: f64) -> Result<(), JsError> {
        let id = session.underlay_id(underlay)?;
        session.edited(|event| {
            let found = event.underlays.iter_mut().find(|candidate| candidate.id == id).ok_or("下絵が無い")?;
            found.to_reference.tx += dx;
            found.to_reference.ty += dy;
            Ok(())
        })?;
        session.after_change();
        Ok(())
    }

    pub fn drop_north_line_symbols(session: &mut CanvasSession, underlay: &str) -> Result<(), JsError> {
        let id = session.underlay_id(underlay)?;
        session.edited(|event| {
            let found = event.underlays.iter_mut().find(|candidate| candidate.id == id).ok_or("下絵が無い")?;
            found.north_line_symbols = NorthLineSymbols::None;
            Ok(())
        })
    }
}
