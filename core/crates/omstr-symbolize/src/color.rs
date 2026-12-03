use omstr_ocad::{Cmyk, OcadColor};

pub fn naive_rgb(cmyk: &Cmyk) -> [f64; 3] {
    let k = 1.0 - cmyk.k / 100.0;
    [(1.0 - cmyk.c / 100.0) * k, (1.0 - cmyk.m / 100.0) * k, (1.0 - cmyk.y / 100.0) * k]
}

pub fn layer_opacity(color: &OcadColor) -> f64 {
    let opacity = color.opacity_percent / 100.0;
    if opacity.is_nan() {
        1.0
    } else {
        opacity.clamp(0.0, 1.0)
    }
}
