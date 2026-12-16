use omstr_model::event::Event;
use omstr_model::north_line_omission::{DrawnNorthLineRules, UnderlayNorthLineSymbols};
use omstr_model::sheet::{PrintSheet, SheetID, SheetWindowID};
use omstr_model::sheet_layout::{SheetGeometry, SheetWindowLayout, WindowOutline};
use omstr_model::sheet_title::{SheetTitle, TitleMeasures};
use omstr_model::symbology::CourseSymbolCatalog;
use omstr_path::{Point, Rect};
use omstr_text::FontLibrary;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SheetNoticeKind {
    OutsideMap,
    PaperEdge,
    Overlap,
    SymbolsDoNotFit,
    Forked,
    NorthLines,
}

impl SheetNoticeKind {
    pub const ALL: [SheetNoticeKind; 6] = [
        SheetNoticeKind::OutsideMap,
        SheetNoticeKind::PaperEdge,
        SheetNoticeKind::Overlap,
        SheetNoticeKind::SymbolsDoNotFit,
        SheetNoticeKind::Forked,
        SheetNoticeKind::NorthLines,
    ];

    pub fn tag(self) -> &'static str {
        match self {
            SheetNoticeKind::OutsideMap => "地図の外",
            SheetNoticeKind::PaperEdge => "紙の縁",
            SheetNoticeKind::Overlap => "重なり",
            SheetNoticeKind::SymbolsDoNotFit => "記号が入らない",
            SheetNoticeKind::Forked => "分岐あり",
            SheetNoticeKind::NorthLines => "磁北線あり",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SheetNoticeSubject {
    Window { id: SheetWindowID, number: usize },
    Title,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SheetNoticeCounterpart {
    Window { number: usize },
    Title,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct SheetNotice {
    pub sheet: SheetID,
    pub sheet_name: String,
    pub subject: SheetNoticeSubject,
    pub kind: SheetNoticeKind,
    pub counterpart: Option<SheetNoticeCounterpart>,
}

impl SheetNotice {
    pub fn window(&self) -> Option<&SheetWindowID> {
        match &self.subject {
            SheetNoticeSubject::Window { id, .. } => Some(id),
            SheetNoticeSubject::Title => None,
        }
    }

    fn subject_text(&self) -> String {
        match &self.subject {
            SheetNoticeSubject::Window { number, .. } => format!("窓 {number}"),
            SheetNoticeSubject::Title => "見出し".to_string(),
        }
    }

    pub fn message(&self) -> String {
        let head = format!("シート「{}」 {}", self.sheet_name, self.subject_text());
        match self.kind {
            SheetNoticeKind::OutsideMap => format!("{head}が地図の外にはみ出しています（はみ出した所は白く刷られます）"),
            SheetNoticeKind::PaperEdge => format!("{head}が紙の縁から 5 mm より内側に入っています（刷れない所にかかります）"),
            SheetNoticeKind::Overlap => match self.counterpart {
                Some(SheetNoticeCounterpart::Window { number }) => format!("{head}が窓 {number} と重なっています"),
                Some(SheetNoticeCounterpart::Title) | None => format!("{head}が見出しと重なっています"),
            },
            SheetNoticeKind::SymbolsDoNotFit => format!("{head}にコースの記号が入りきっていません（大きさか地図の中心を直してください）"),
            SheetNoticeKind::Forked => format!("{head}のコースに分岐があります（窓には地図だけを刷ります）"),
            SheetNoticeKind::NorthLines => format!("{head} の地図を回していますが、磁北線が出ています（北が分かります）"),
        }
    }
}

pub const SHEET_NOTICE_TOLERANCE: f64 = 1e-6;

pub struct SheetNoticeContext<'a> {
    pub library: &'a FontLibrary,
    pub measures: &'a TitleMeasures<'a>,
    pub catalog: &'a CourseSymbolCatalog,
}

pub fn sheet_notices(event: &Event, north_lines: Option<&UnderlayNorthLineSymbols>, context: &SheetNoticeContext) -> Vec<SheetNotice> {
    sheet_notices_with(event, north_lines, context, &|sheet| event.window_layouts(sheet, context.catalog))
}

pub fn sheet_notices_with<'a>(
    event: &Event,
    north_lines: Option<&UnderlayNorthLineSymbols>,
    context: &SheetNoticeContext,
    layouts_of: &dyn Fn(&PrintSheet) -> Vec<SheetWindowLayout<'a>>,
) -> Vec<SheetNotice> {
    event.sheets.iter().flat_map(|sheet| sheet_notices_of_layouts(event, sheet, &layouts_of(sheet), north_lines, context)).collect()
}

pub fn sheet_notices_for(
    event: &Event,
    sheet: &PrintSheet,
    north_lines: Option<&UnderlayNorthLineSymbols>,
    context: &SheetNoticeContext,
) -> Vec<SheetNotice> {
    sheet_notices_of_layouts(event, sheet, &event.window_layouts(sheet, context.catalog), north_lines, context)
}

fn sheet_notices_of_layouts(
    event: &Event,
    sheet: &PrintSheet,
    layouts: &[SheetWindowLayout],
    north_lines: Option<&UnderlayNorthLineSymbols>,
    context: &SheetNoticeContext,
) -> Vec<SheetNotice> {
    let geometry = SheetGeometry::new(sheet.paper);
    let clearance = geometry.clearance_rect().inset_by(-SHEET_NOTICE_TOLERANCE, -SHEET_NOTICE_TOLERANCE);
    let title = sheet.draws_title.then(|| SheetTitle::layout(event, sheet, context.library, context.measures).bounds);
    let map_extent = event.reference_map_extent();
    let notice = |layout: &SheetWindowLayout, kind: SheetNoticeKind, counterpart: Option<SheetNoticeCounterpart>| SheetNotice {
        sheet: sheet.id.clone(),
        sheet_name: sheet.name.clone(),
        subject: SheetNoticeSubject::Window { id: layout.window.id.clone(), number: layout.number },
        kind,
        counterpart,
    };
    let mut notices = Vec::new();
    for (index, layout) in layouts.iter().enumerate() {
        let occupied = layout.occupied_outlines(sheet.draws_title, sheet.draws_cut_lines);
        if let Some(extent) = map_extent {
            if !lies_within(layout, extent) {
                notices.push(notice(layout, SheetNoticeKind::OutsideMap, None));
            }
        }
        if !occupied.iter().all(|outline| outline.is_inside(clearance)) {
            notices.push(notice(layout, SheetNoticeKind::PaperEdge, None));
        }
        for other in &layouts[..index] {
            let other_occupied = other.occupied_outlines(sheet.draws_title, sheet.draws_cut_lines);
            if occupied.iter().any(|mine| other_occupied.iter().any(|theirs| theirs.overlaps(mine))) {
                notices.push(notice(layout, SheetNoticeKind::Overlap, Some(SheetNoticeCounterpart::Window { number: other.number })));
            }
        }
        if let Some(title) = title {
            let against_title = WindowOutline::Rectangle(title);
            if occupied.iter().any(|mine| mine.overlaps(&against_title)) {
                notices.push(notice(layout, SheetNoticeKind::Overlap, Some(SheetNoticeCounterpart::Title)));
            }
        }
        if !layout.draws_course {
            notices.push(notice(layout, SheetNoticeKind::Forked, None));
        } else if !layout.symbols_fit {
            notices.push(notice(layout, SheetNoticeKind::SymbolsDoNotFit, None));
        }
        if let Some(lines) = north_lines {
            if shows_north_lines(event, layout, lines) {
                notices.push(notice(layout, SheetNoticeKind::NorthLines, None));
            }
        }
    }
    if let Some(title) = title {
        if !WindowOutline::Rectangle(title).is_inside(clearance) {
            notices.push(SheetNotice {
                sheet: sheet.id.clone(),
                sheet_name: sheet.name.clone(),
                subject: SheetNoticeSubject::Title,
                kind: SheetNoticeKind::PaperEdge,
                counterpart: None,
            });
        }
    }
    notices
}

pub fn shows_north_lines(event: &Event, layout: &SheetWindowLayout, north_lines: &UnderlayNorthLineSymbols) -> bool {
    let course = &layout.course;
    if layout.window.rotation_degrees == 0.0 || course.omits_north_lines {
        return false;
    }
    let underlay_lines = north_lines.used_codes.iter().any(|(underlay, used)| {
        let hidden = course.symbol_hiding_for(underlay).hidden_everywhere;
        used.iter().any(|code| !hidden.contains(code))
    });
    underlay_lines
        || DrawnNorthLineRules::appear(
            event,
            course,
            layout.mask_course.mask.as_ref().is_some_and(|mask| mask.whitens()),
            north_lines.underlays_have_north_lines(),
        )
}

fn inset_without_flipping(rect: Rect, dx: f64, dy: f64) -> Option<Rect> {
    let width = rect.width - 2.0 * dx;
    let height = rect.height - 2.0 * dy;
    if width < 0.0 || height < 0.0 {
        return None;
    }
    Some(Rect::new(rect.x + dx, rect.y + dy, width, height))
}

pub fn lies_within(layout: &SheetWindowLayout, map_rect: Rect) -> bool {
    let area = map_rect.inset_by(-SHEET_NOTICE_TOLERANCE, -SHEET_NOTICE_TOLERANCE);
    let map_from_paper = layout.paper_from_map.inverted().unwrap_or(layout.paper_from_map);
    let paper_height = layout.paper_size.height;
    let map_point = |point: Point| Point::new(point.x, paper_height - point.y).applying(&map_from_paper);
    match layout.outline() {
        WindowOutline::Circle { center, radius } => {
            let centre = map_point(center);
            let paper_per_map = layout.paper_from_rotated_map.a.hypot(layout.paper_from_rotated_map.b);
            let r = radius / paper_per_map;
            inset_without_flipping(area, r, r).is_some_and(|inner| inner.contains(centre))
        }
        WindowOutline::Rectangle(rect) => {
            let corners = [
                Point::new(rect.min_x(), rect.min_y()),
                Point::new(rect.max_x(), rect.min_y()),
                Point::new(rect.min_x(), rect.max_y()),
                Point::new(rect.max_x(), rect.max_y()),
            ];
            corners.iter().all(|corner| area.contains(map_point(*corner)))
        }
    }
}
