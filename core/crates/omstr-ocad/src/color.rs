use crate::file::OcadParameterType;
use crate::structures::OcadParameterString;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cmyk {
    pub c: f64,
    pub m: f64,
    pub y: f64,
    pub k: f64,
}

impl Cmyk {
    pub fn new(c: f64, m: f64, y: f64, k: f64) -> Self {
        Cmyk { c, m, y, k }
    }

    pub fn is_close(&self, o: &Cmyk, tolerance: f64) -> bool {
        (self.c - o.c).abs() <= tolerance
            && (self.m - o.m).abs() <= tolerance
            && (self.y - o.y).abs() <= tolerance
            && (self.k - o.k).abs() <= tolerance
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OcadColor {
    pub number: i64,
    pub name: String,
    pub cmyk: Cmyk,
    pub overprint: bool,
    pub opacity_percent: f64,
    pub blend: Option<String>,
    pub table_position: i64,
}

impl OcadColor {
    pub(crate) fn colors_from(strings: &[OcadParameterString]) -> Vec<OcadColor> {
        strings
            .iter()
            .filter(|s| s.string_type == OcadParameterType::COLOR)
            .enumerate()
            .map(|(position, s)| {
                let position = position as i64;
                OcadColor {
                    number: s.int('n').unwrap_or(position),
                    name: s.first_field.clone(),
                    cmyk: Cmyk::new(
                        s.double('c').unwrap_or(0.0),
                        s.double('m').unwrap_or(0.0),
                        s.double('y').unwrap_or(0.0),
                        s.double('k').unwrap_or(0.0),
                    ),
                    overprint: s.int('o').unwrap_or(0) != 0,
                    opacity_percent: s.double('t').unwrap_or(100.0),
                    blend: s.value('b').map(str::to_string),
                    table_position: position,
                }
            })
            .collect()
    }
}
