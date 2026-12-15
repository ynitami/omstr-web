use omstr_model::course_mask::{MaskEditID, MaskEditOperation};
use omstr_model::event::{Course, CourseID, Event};
use omstr_model::rects::map_rect;
use omstr_path::{Fill, Path, Rect};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum MaskNoticeKind {
    WhitensSectionControl,
    WhitensSectionRoute,
    WhitensKeptClearArea,
}

impl MaskNoticeKind {
    pub const ALL: [MaskNoticeKind; 3] =
        [MaskNoticeKind::WhitensSectionControl, MaskNoticeKind::WhitensSectionRoute, MaskNoticeKind::WhitensKeptClearArea];

    fn order(self) -> usize {
        MaskNoticeKind::ALL.iter().position(|kind| *kind == self).unwrap_or(0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct MaskNotice {
    pub course: CourseID,
    pub course_name: String,
    pub edit: MaskEditID,
    pub kind: MaskNoticeKind,
}

impl MaskNotice {
    pub fn message(&self) -> String {
        match self.kind {
            MaskNoticeKind::WhitensSectionControl => format!("{}: 白を足す手修正が、マスク区間のコントロールの位置を白くしています", self.course_name),
            MaskNoticeKind::WhitensSectionRoute => {
                format!("{}: 白を足す手修正が、マスク区間の見える領域（window は R、コリドーは W/2 の内側）を白くしています", self.course_name)
            }
            MaskNoticeKind::WhitensKeptClearArea => {
                format!("{}: 白を足す手修正が、マスク区間の外のレッグとコントロールを守る距離の内側を白くしています", self.course_name)
            }
        }
    }
}

pub const NOTICE_SLIVER: f64 = 0.05;

pub fn notice_frame() -> Rect {
    Rect::new(-100_000.0, -100_000.0, 200_000.0, 200_000.0)
}

pub fn has_area(path: &Path) -> bool {
    let Some(bounds) = path.bounding_box() else { return false };
    !path.is_empty() && bounds.width > NOTICE_SLIVER && bounds.height > NOTICE_SLIVER
}

fn adds_white(operation: &MaskEditOperation) -> bool {
    *operation == MaskEditOperation::AddWhite
}

pub fn mask_notices(event: &Event) -> Vec<MaskNotice> {
    let mut notices = Vec::new();
    for course in &event.courses {
        let Some(mask) = &course.mask else { continue };
        if !mask.edits.iter().any(|edit| edit.is_enabled && adds_white(&edit.operation)) {
            continue;
        }
        let mut found: Vec<MaskNotice> = Vec::new();
        for drawn in masked_courses(event, course) {
            for (edit, kind) in mask_notice_kinds(event, &drawn) {
                let notice = MaskNotice { course: course.id.clone(), course_name: course.name.clone(), edit, kind };
                if !found.contains(&notice) {
                    found.push(notice);
                }
            }
        }
        let order: Vec<&MaskEditID> = mask.edits.iter().map(|edit| &edit.id).collect();
        let position = |id: &MaskEditID| order.iter().position(|candidate| *candidate == id).unwrap_or(0);
        found.sort_by(|a, b| position(&a.edit).cmp(&position(&b.edit)).then_with(|| a.kind.order().cmp(&b.kind.order())));
        notices.extend(found);
    }
    notices
}

fn masked_courses(event: &Event, course: &Course) -> Vec<Course> {
    if !course.has_forking_elements() {
        return vec![course.clone()];
    }
    let Ok(output) = event.output_variations(course) else { return Vec::new() };
    output.variations.iter().filter_map(|variation| event.flattened(course, variation)).collect()
}

fn mask_notice_kinds(event: &Event, course: &Course) -> Vec<(MaskEditID, MaskNoticeKind)> {
    let Some(mask) = &course.mask else { return Vec::new() };
    let Some(layout) = event.mask_layout(course, None) else { return Vec::new() };
    let frame = course.print_area.as_ref().map_or_else(notice_frame, map_rect);
    let Some(geometry) = event.mask_geometry(course, frame, None) else { return Vec::new() };
    let section_controls: Vec<_> = layout.sections.iter().flat_map(|section| section.controls.iter().copied()).collect();
    let mut kinds = Vec::new();
    for edit in mask.edits.iter().filter(|edit| edit.is_enabled && adds_white(&edit.operation)) {
        let whitened = edit.shape.path().intersection(&geometry.white, Fill::WINDING);
        if !has_area(&whitened) {
            continue;
        }
        if section_controls.iter().any(|point| whitened.contains(*point, Fill::WINDING)) {
            kinds.push((edit.id.clone(), MaskNoticeKind::WhitensSectionControl));
        }
        if has_area(&whitened.intersection(&geometry.visible_area, Fill::WINDING)) {
            kinds.push((edit.id.clone(), MaskNoticeKind::WhitensSectionRoute));
        }
        if has_area(&whitened.intersection(&geometry.kept_clear, Fill::WINDING)) {
            kinds.push((edit.id.clone(), MaskNoticeKind::WhitensKeptClearArea));
        }
    }
    kinds
}
