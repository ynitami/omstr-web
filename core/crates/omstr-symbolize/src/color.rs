use omstr_ocad::OcadColor;

pub fn rgba(color: &OcadColor) -> [f32; 4] {
    let cyan = color.cmyk.c as f32;
    let magenta = color.cmyk.m as f32;
    let yellow = color.cmyk.y as f32;
    let black = color.cmyk.k as f32;
    let opacity_percent = color.opacity_percent as f32;
    let k = 1.0 - black / 100.0;
    [
        (1.0 - cyan / 100.0) * k,
        (1.0 - magenta / 100.0) * k,
        (1.0 - yellow / 100.0) * k,
        (opacity_percent / 100.0).clamp(0.0, 1.0),
    ]
}
