use omstr_model::event::Event;
use omstr_model::north_line_omission::UnderlayNorthLineSymbols;

use crate::course_checks::CourseChecks;
use crate::finding_summary::{findings_of_every_course, Cancelled, MergedFinding};
use crate::mask_notices::{mask_notices, MaskNotice};
use crate::paper_notices::{paper_notices, PaperNotice};
use crate::sheet_notices::{sheet_notices, SheetNotice, SheetNoticeContext};

#[derive(Clone, Debug, PartialEq)]
pub struct EveryCourseNotices {
    pub findings: Vec<MergedFinding>,
    pub mask_notices: Vec<MaskNotice>,
    pub sheet_notices: Vec<SheetNotice>,
    pub paper_notices: Vec<PaperNotice>,
}

pub fn notices_of_every_course(
    checks: &CourseChecks,
    event: &Event,
    north_lines: Option<&UnderlayNorthLineSymbols>,
    context: &SheetNoticeContext,
    should_stop: &mut impl FnMut() -> bool,
) -> Result<EveryCourseNotices, Cancelled> {
    let findings = findings_of_every_course(checks, event, should_stop)?;
    if should_stop() {
        return Err(Cancelled);
    }
    let masks = mask_notices(event);
    let sheets = sheet_notices(event, north_lines, context);
    if should_stop() {
        return Err(Cancelled);
    }
    Ok(EveryCourseNotices { findings, mask_notices: masks, sheet_notices: sheets, paper_notices: paper_notices(event) })
}
