use omstr_model::event::{CourseID, Event};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PaperNoticeKind {
    CourseDoesNotFitA3,
    PrintAreaDoesNotFitA3,
}

impl PaperNoticeKind {
    pub const ALL: [PaperNoticeKind; 2] = [PaperNoticeKind::CourseDoesNotFitA3, PaperNoticeKind::PrintAreaDoesNotFitA3];
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct PaperNotice {
    pub course: CourseID,
    pub course_name: String,
    pub print_scale: i64,
    pub kind: PaperNoticeKind,
}

impl PaperNotice {
    pub fn message(&self) -> String {
        match self.kind {
            PaperNoticeKind::CourseDoesNotFitA3 => format!("コースが A3 横に入りません（1:{}）", self.print_scale),
            PaperNoticeKind::PrintAreaDoesNotFitA3 => format!("印刷範囲が A3 横に入りません（1:{}）", self.print_scale),
        }
    }
}

pub fn paper_notices(event: &Event) -> Vec<PaperNotice> {
    event
        .courses
        .iter()
        .filter_map(|course| {
            let page = event.print_page(course)?;
            if page.fits {
                return None;
            }
            Some(PaperNotice {
                course: course.id.clone(),
                course_name: course.name.clone(),
                print_scale: course.print_scale,
                kind: if page.is_automatic { PaperNoticeKind::CourseDoesNotFitA3 } else { PaperNoticeKind::PrintAreaDoesNotFitA3 },
            })
        })
        .collect()
}
