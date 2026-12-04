use std::collections::HashSet;

use omstr_path::{Point, Rect};
use omstr_text::{postscript_face, BundledFace, FontLibrary, FontMeasures, LineLayout, Measures};

use crate::event::{Course, Event};
use crate::sheet::{PrintSheet, SheetAngle};
use crate::sheet_layout::SheetMeasure;
use crate::split_ranges::SplitRange;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetTitleWindowEntry {
    pub number: usize,
    pub course: String,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetTitleEntries {
    pub name: String,
    pub scale: Option<String>,
    pub windows: Vec<SheetTitleWindowEntry>,
}

pub struct SheetTitle;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TitleFont {
    pub face: BundledFace,
    pub size: f64,
}

#[derive(Clone, Copy)]
pub struct TitleMeasures<'a> {
    pub regular: &'a dyn Measures,
    pub bold: &'a dyn Measures,
}

impl TitleMeasures<'static> {
    pub const BUNDLED: TitleMeasures<'static> = TitleMeasures { regular: &FontMeasures, bold: &FontMeasures };
}

impl<'a> TitleMeasures<'a> {
    fn for_weight(&self, bold: bool) -> &'a dyn Measures {
        if bold {
            self.bold
        } else {
            self.regular
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SheetTitleBadge {
    pub number: usize,
    pub center: Point,
    pub diameter: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SheetTitleLine {
    pub text: String,
    pub font_size: f64,
    pub bold: bool,
    pub face: BundledFace,
    pub baseline_origin: Point,
    pub width: f64,
    pub badge: Option<SheetTitleBadge>,
    pub glyphs: LineLayout,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SheetTitleLayout {
    pub lines: Vec<SheetTitleLine>,
    pub bounds: Rect,
}

struct TitleRow {
    text: String,
    size: f64,
    bold: bool,
    badge: Option<usize>,
    gap_before: f64,
}

impl SheetTitle {
    pub const REGULAR_FONT_NAME: &'static str = "HiraginoSans-W3";
    pub const BOLD_FONT_NAME: &'static str = "HiraginoSans-W6";
    pub const NAME_SIZE: f64 = 5.0;
    pub const SCALE_SIZE: f64 = 2.6;
    pub const COURSE_SIZE: f64 = 3.0;
    pub const DETAIL_SIZE: f64 = 2.4;
    pub const LIST_BADGE_DIAMETER: f64 = 3.8;
    pub const BADGE_TEXT_GAP: f64 = 1.4;
    pub const LINE_GAP_FACTOR: f64 = 0.5;
    pub const BLOCK_GAP: f64 = 3.0;

    pub fn font(size: f64, bold: bool) -> TitleFont {
        let name = if bold { SheetTitle::BOLD_FONT_NAME } else { SheetTitle::REGULAR_FONT_NAME };
        TitleFont { face: postscript_face(name).expect("the title font names are bundled PostScript names"), size }
    }

    pub fn line(text: &str, size: f64, bold: bool, library: &FontLibrary, measures: &TitleMeasures) -> LineLayout {
        let font = SheetTitle::font(size, bold);
        library.layout_line_with(text, font.face, font.size, measures.for_weight(bold))
    }

    pub fn width(text: &str, size: f64, bold: bool, library: &FontLibrary, measures: &TitleMeasures) -> f64 {
        SheetTitle::line(text, size, bold, library, measures).width
    }

    pub fn layout(event: &Event, sheet: &PrintSheet, library: &FontLibrary, measures: &TitleMeasures) -> SheetTitleLayout {
        let rows = SheetTitle::rows(SheetTitle::entries(event, sheet));
        let indent = SheetTitle::LIST_BADGE_DIAMETER + SheetTitle::BADGE_TEXT_GAP;
        let mut y = 0.0;
        let mut lines = Vec::with_capacity(rows.len());
        for (index, row) in rows.iter().enumerate() {
            y += row.gap_before + if index == 0 { row.size * 0.88 } else { row.size };
            let in_list = row.badge.is_some() || (index > 0 && rows[index - 1].badge.is_some());
            let x = if in_list { indent } else { 0.0 };
            let glyphs = SheetTitle::line(&row.text, row.size, row.bold, library, measures);
            let badge = row.badge.map(|number| SheetTitleBadge {
                number,
                center: Point::new(SheetTitle::LIST_BADGE_DIAMETER / 2.0, y - row.size * 0.36),
                diameter: SheetTitle::LIST_BADGE_DIAMETER,
            });
            lines.push(SheetTitleLine {
                text: row.text.clone(),
                font_size: row.size,
                bold: row.bold,
                face: SheetTitle::font(row.size, row.bold).face,
                baseline_origin: Point::new(x, y),
                width: glyphs.width,
                badge,
                glyphs,
            });
        }
        let width = lines.iter().map(|line| line.baseline_origin.x + line.width).fold(0.0, f64::max);
        let height = y + rows.last().map_or(0.0, |row| row.size) * 0.25;
        let origin = SheetTitle::top_left(sheet, width);
        for line in &mut lines {
            line.baseline_origin = Point::new(line.baseline_origin.x + origin.x, line.baseline_origin.y + origin.y);
            if let Some(badge) = &mut line.badge {
                badge.center = Point::new(badge.center.x + origin.x, badge.center.y + origin.y);
            }
        }
        SheetTitleLayout { lines, bounds: Rect::new(origin.x, origin.y, width, height) }
    }

    fn rows(content: SheetTitleEntries) -> Vec<TitleRow> {
        let mut rows = vec![TitleRow { text: content.name, size: SheetTitle::NAME_SIZE, bold: true, badge: None, gap_before: 0.0 }];
        if let Some(scale) = content.scale {
            rows.push(TitleRow { text: scale, size: SheetTitle::SCALE_SIZE, bold: false, badge: None, gap_before: SheetTitle::NAME_SIZE * SheetTitle::LINE_GAP_FACTOR });
        }
        for (offset, window) in content.windows.into_iter().enumerate() {
            let gap = if offset == 0 { SheetTitle::BLOCK_GAP } else { SheetTitle::BLOCK_GAP * 0.6 };
            rows.push(TitleRow { text: window.course, size: SheetTitle::COURSE_SIZE, bold: true, badge: Some(window.number), gap_before: gap });
            rows.push(TitleRow { text: window.detail, size: SheetTitle::DETAIL_SIZE, bold: false, badge: None, gap_before: SheetTitle::COURSE_SIZE * 0.3 });
        }
        rows
    }

    fn top_left(sheet: &PrintSheet, width: f64) -> Point {
        if let Some(position) = sheet.title_position {
            return Point::new(position.x, position.y);
        }
        let (paper_width, _) = sheet.paper.millimetres();
        Point::new(paper_width - SheetMeasure::TITLE_INSET - width, SheetMeasure::TITLE_INSET)
    }

    pub fn orientation_text(degrees: f64, omits_north_lines: bool) -> String {
        if SheetTitle::is_north_up(degrees) {
            return "北が上".to_string();
        }
        if omits_north_lines {
            "回した地図".to_string()
        } else {
            format!("{}° 回した地図", SheetTitle::shown_degrees(degrees))
        }
    }

    pub fn is_north_up(degrees: f64) -> bool {
        SheetTitle::shown_degrees(degrees) == 0
    }

    pub fn shown_degrees(degrees: f64) -> i64 {
        (SheetAngle::normalized(degrees).round() as i64) % 360
    }

    pub fn scale_text(scale: i64) -> String {
        format!("1:{scale}")
    }

    pub fn length_text(event: &Event, course: &Course) -> String {
        if course.has_forking_elements() {
            return "分岐あり".to_string();
        }
        kilometres(event.length(course).metres)
    }

    pub fn range_length_text(event: &Event, course: &Course, range: Option<&SplitRange>) -> String {
        match range {
            None => SheetTitle::length_text(event, course),
            Some(range) => kilometres(event.split_range_length(range, course).metres),
        }
    }

    pub fn window_name(course: &Course, range: Option<&SplitRange>) -> String {
        match range {
            None => course.name.clone(),
            Some(range) => format!("{}・分割範囲 {}", course.name, range.number),
        }
    }

    pub fn entries(event: &Event, sheet: &PrintSheet) -> SheetTitleEntries {
        let scales: HashSet<i64> = sheet.windows.iter().filter_map(|window| event.course(&window.course)).map(|course| course.print_scale).collect();
        let shared_scale = if scales.len() == 1 { scales.into_iter().next() } else { None };
        let windows = sheet
            .windows
            .iter()
            .enumerate()
            .filter_map(|(index, window)| {
                let course = event.course(&window.course)?;
                let range = if course.has_forking_elements() { None } else { course.split_range(window.range.as_ref()) };
                let mut parts = vec![
                    SheetTitle::range_length_text(event, course, range.as_ref()),
                    SheetTitle::orientation_text(window.rotation_degrees, course.omits_north_lines),
                ];
                if shared_scale.is_none() {
                    parts.insert(0, SheetTitle::scale_text(course.print_scale));
                }
                Some(SheetTitleWindowEntry {
                    number: index + 1,
                    course: SheetTitle::window_name(course, range.as_ref()),
                    detail: parts.join("・"),
                })
            })
            .collect();
        SheetTitleEntries { name: sheet.name.clone(), scale: shared_scale.map(SheetTitle::scale_text), windows }
    }
}

fn kilometres(metres: f64) -> String {
    format!("{:.2} km", metres / 1000.0)
}
