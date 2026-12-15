use omstr_model::course_mask::{LengthUnit, MapLength, MaskSection, MaskStyle};
use omstr_model::symbol_hiding::WhiteContent;

pub const LENGTH_UNITS: [LengthUnit; 4] =
    [LengthUnit::GroundMetres, LengthUnit::MapMillimetres, LengthUnit::PrintMillimetres, LengthUnit::PrintMillimetresScaledLikeCourseSymbols];

pub const MASK_STYLES: [MaskStyle; 2] = [MaskStyle::Window, MaskStyle::Corridor];

pub const WHITE_CONTENTS: [WhiteContent; 2] = [WhiteContent::White, WhiteContent::MapWithoutHiddenSymbols];

pub const OVERVIEW_HAS_NO_WHITE: &str = "全体図には白を出しません。代表のバリエーションに戻すと、白を確かめて編集できます";
pub const OCAD_PAINTS_THE_WHITE: &str = "OCAD の書き出しでは、白の部分を白で塗ります";
pub const WHITE_LIST_HAS_NO_EFFECT_YET: &str = "白で隠す記号がまだ無いので、白の部分は元の地図と同じに見えます";
pub const NO_EDITS_YET: &str = "まだありません";

pub fn length_unit_label(unit: LengthUnit) -> &'static str {
    match unit {
        LengthUnit::GroundMetres => "地上 m",
        LengthUnit::MapMillimetres => "地図 mm",
        LengthUnit::PrintMillimetres => "印刷 mm",
        LengthUnit::PrintMillimetresScaledLikeCourseSymbols => "印刷 mm（記号の倍率）",
    }
}

pub fn mask_style_label(style: MaskStyle) -> &'static str {
    match style {
        MaskStyle::Window => "ウィンドウ",
        MaskStyle::Corridor => "コリドー",
    }
}

pub fn white_content_label(content: WhiteContent) -> &'static str {
    match content {
        WhiteContent::White => "白で塗る",
        WhiteContent::MapWithoutHiddenSymbols => "記号を減らした地図",
    }
}

pub fn white_opacity_explanation(content: WhiteContent) -> &'static str {
    match content {
        WhiteContent::White => "白の不透明さです",
        WhiteContent::MapWithoutHiddenSymbols => "白で隠した記号をどれだけ消すかです",
    }
}

pub fn swift_g(value: f64) -> String {
    if value == 0.0 || !value.is_finite() {
        return format!("{value}");
    }
    let magnitude = value.abs().log10().floor() as i32;
    if !(-5..6).contains(&magnitude) {
        return format!("{value:e}");
    }
    let decimals = (5 - magnitude).max(0) as usize;
    let fixed = format!("{value:.decimals$}");
    if fixed.contains('.') {
        fixed.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        fixed
    }
}

pub fn length_text(length: &MapLength) -> String {
    format!("{} {}", swift_g(length.value), length_unit_label(length.unit))
}

pub fn section_size_title(style: MaskStyle) -> &'static str {
    match style {
        MaskStyle::Window => "半径",
        MaskStyle::Corridor => "幅",
    }
}

pub fn section_size(section: &MaskSection) -> &MapLength {
    match section.style {
        MaskStyle::Window => &section.radius,
        MaskStyle::Corridor => &section.width,
    }
}

pub fn section_measure(section: &MaskSection) -> String {
    format!("{} {}", section_size_title(section.style), length_text(section_size(section)))
}
