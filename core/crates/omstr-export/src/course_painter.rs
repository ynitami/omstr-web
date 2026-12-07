use omstr_model::course_layout::{LayoutItem, LayoutShape};
use omstr_path::{FillRule, LineCap, LineJoin};
use omstr_symbolize::color::naive_rgb;
use omstr_symbolize::purple_insertion::PURPLE;

use crate::mark::{Blend, Mark, MarkShape, PaintColor, StrokeMark};

pub fn purple() -> PaintColor {
    let [red, green, blue] = naive_rgb(&PURPLE);
    PaintColor::opaque(red, green, blue)
}

pub fn course_marks<'a>(items: impl IntoIterator<Item = &'a LayoutItem>, color: PaintColor, blend: Blend) -> Vec<Mark> {
    items.into_iter().map(|item| Mark { shape: course_shape(&item.shape), color, blend }).collect()
}

fn course_shape(shape: &LayoutShape) -> MarkShape {
    match shape {
        LayoutShape::Fill(path) => MarkShape::Fill { path: path.clone(), rule: FillRule::Winding },
        LayoutShape::Stroke(stroke) => MarkShape::Stroke(StrokeMark {
            path: stroke.path.clone(),
            width: stroke.width,
            dash: stroke.dash.clone(),
            cap: LineCap::Butt,
            join: LineJoin::Miter,
            miter_limit: StrokeMark::CORE_GRAPHICS_MITER_LIMIT,
            clip: stroke.clip.clone(),
        }),
    }
}
