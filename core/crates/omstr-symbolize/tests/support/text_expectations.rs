#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExpectedMetricDifference {
    pub face: &'static str,
    pub cap_height: f64,
    pub ascent: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExpectedLineDifference {
    pub face: &'static str,
    pub text: &'static str,
    pub glyph_x: &'static [f64],
    pub width: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExpectedTextDifferences {
    pub metrics: &'static [ExpectedMetricDifference],
    pub lines: &'static [ExpectedLineDifference],
}

pub const EXPECTED_TEXT_DIFFERENCES: ExpectedTextDifferences = ExpectedTextDifferences {
    metrics: &[
        ExpectedMetricDifference { face: "Regular", cap_height: 0.028320312, ascent: 0.0 },
        ExpectedMetricDifference { face: "Bold", cap_height: 0.027832031, ascent: 0.0 },
        ExpectedMetricDifference { face: "Italic", cap_height: 0.027832031, ascent: 0.0 },
        ExpectedMetricDifference { face: "BoldItalic", cap_height: 0.02734375, ascent: 0.0 },
    ],
    lines: &[
        ExpectedLineDifference { face: "Bold", text: "Omstr Hill", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "BoldItalic", text: "Omstr Hill", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Italic", text: "Omstr Hill", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "AV To 11 Wa Ty", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "After empty", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Ag0", glyph_x: &[0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Ag1", glyph_x: &[0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Ag10", glyph_x: &[0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Ag2", glyph_x: &[0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Ag3", glyph_x: &[0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Ag4", glyph_x: &[0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Ag5", glyph_x: &[0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Ag6", glyph_x: &[0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Ag7", glyph_x: &[0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Ag8", glyph_x: &[0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Ag9", glyph_x: &[0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Along the path", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "ArialMT name", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Boxed text", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "First", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Framed 0", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Framed 1", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Framed 2", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Framed 3", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Missing 無い書体", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Omstr Hill", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "PostScript 名の池", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Second line", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Turned", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Two points", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Välimäki Ñandú Øre", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "Windows の書体", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
        ExpectedLineDifference { face: "Regular", text: "lower case arial", glyph_x: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], width: 0.0 },
    ],
};
