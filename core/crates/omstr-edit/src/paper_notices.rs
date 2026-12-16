use omstr_model::event::{CourseID, Event};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PaperNoticeKind {
    CourseDoesNotFitPaper,
}

impl PaperNoticeKind {
    pub const ALL: [PaperNoticeKind; 1] = [PaperNoticeKind::CourseDoesNotFitPaper];
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct PaperNotice {
    pub course: CourseID,
    pub course_name: String,
    pub print_scale: i64,
    pub paper: String,
    pub kind: PaperNoticeKind,
}

impl PaperNotice {
    pub fn message(&self) -> String {
        match self.kind {
            PaperNoticeKind::CourseDoesNotFitPaper => format!("コースが印刷範囲（{}）に入りません（1:{}）", self.paper, self.print_scale),
        }
    }
}

pub fn paper_notices(event: &Event) -> Vec<PaperNotice> {
    event
        .courses
        .iter()
        .filter_map(|course| {
            let frame = event.course_paper_frame(course)?;
            if frame.holds_course {
                return None;
            }
            Some(PaperNotice {
                course: course.id.clone(),
                course_name: course.name.clone(),
                print_scale: course.print_scale,
                paper: frame.paper.title(),
                kind: PaperNoticeKind::CourseDoesNotFitPaper,
            })
        })
        .collect()
}
